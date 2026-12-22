import React, { useEffect, useMemo, useRef, useState } from 'react';
import {
  View,
  Text,
  StyleSheet,
  ScrollView,
  RefreshControl,
  ActivityIndicator,
  Image,
  TouchableOpacity,
  AccessibilityInfo,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import LineChart from '../components/LineChart';
import NetworkHealthCard from '../components/NetworkHealthCard';
import { fetchSummary, fetchFeatures, fetchHistoryV2, fetchNonListening } from '../services/api';
import { useTheme } from '../theme';
import { formatNumber, formatPct, formatDelta } from '../utils/format';

const CHART_HEIGHT = 200;

// Gaps caused by Crawly (server-side outages), returned by /api/v2/history.
const GAP_NETWORK_TEXT = {
  onion: 'Crawly lost its Tor connection',
  i2p: 'Crawly lost its I2P connection',
  clearnet: 'Crawly lost its IPv4/IPv6 connection',
};
// One note per network at most: several gaps are merged into a single line,
// and gaps under 10 minutes are ignored (they do not show on the chart).
const MIN_GAP_MS = 10 * 60 * 1000;
const summarizeGaps = (gaps) => {
  const byNetwork = new Map();
  for (const gap of gaps || []) {
    const start = Date.parse(gap.start);
    const end = gap.end ? Date.parse(gap.end) : null;
    if (Number.isNaN(start)) continue;
    if (end !== null && end - start < MIN_GAP_MS) continue;
    const g = byNetwork.get(gap.network);
    if (!g) {
      byNetwork.set(gap.network, { network: gap.network, start: gap.start, end: gap.end || null, count: 1 });
    } else {
      g.count += 1;
      if (start < Date.parse(g.start)) g.start = gap.start;
      if (g.end !== null && (end === null || end > Date.parse(g.end))) g.end = gap.end || null;
    }
  }
  return Array.from(byNetwork.values()).slice(0, 3);
};

const formatGapDay = (iso) =>
  new Date(iso).toLocaleDateString(undefined, { day: 'numeric', month: 'short' });
const HERO_ANIM_MS = 600;

// History metrics accepted by /api/v2/history (metric + share flag)
const METRICS = [
  { key: 'reachable', label: 'Reachable', metric: 'reachable', share: false },
  { key: 'tor', label: 'Tor', metric: 'network:onion', share: false },
  { key: 'ipv4', label: 'IPv4', metric: 'network:ipv4', share: false },
  { key: 'ipv6', label: 'IPv6', metric: 'network:ipv6', share: false },
  { key: 'knots', label: 'Knots share', metric: 'client:Bitcoin Knots', share: true },
  { key: 'p2pv2', label: 'P2P v2 share', metric: 'service:p2p_v2', share: true },
];

const RANGES = [
  { key: '7d', label: '7d' },
  { key: '30d', label: '30d' },
  { key: '90d', label: '90d' },
  { key: '1y', label: '1y' },
];

const NETWORKS = [
  { key: 'ipv4', label: 'IPv4' },
  { key: 'ipv6', label: 'IPv6' },
  { key: 'onion', label: 'Tor' },
  { key: 'i2p', label: 'I2P' },
  { key: 'cjdns', label: 'CJDNS' },
];

const Chip = ({ label, selected, onPress }) => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);
  return (
    <TouchableOpacity
      style={[styles.chip, selected && styles.chipActive]}
      onPress={onPress}
      hitSlop={{ top: 4, bottom: 4, left: 2, right: 2 }}
      accessibilityRole="button"
      accessibilityLabel={label}
      accessibilityState={{ selected }}
    >
      <Text style={[styles.chipText, selected && styles.chipTextActive]}>{label}</Text>
    </TouchableOpacity>
  );
};

const DashboardScreen = ({ navigation }) => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);
  const [summary, setSummary] = useState(null);
  const [features, setFeatures] = useState(null);
  const [nonListening, setNonListening] = useState(null);
  const [summaryError, setSummaryError] = useState(null);
  const [featuresError, setFeaturesError] = useState(null);
  const [nonListeningError, setNonListeningError] = useState(null);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [lastUpdated, setLastUpdated] = useState(null);

  const [metric, setMetric] = useState(METRICS[0].key);
  const [range, setRange] = useState('7d');
  const [history, setHistory] = useState(null);
  const [historyGaps, setHistoryGaps] = useState([]);
  const [historyNonce, setHistoryNonce] = useState(0);
  const [historyLoading, setHistoryLoading] = useState(true);
  const [historyError, setHistoryError] = useState(null);

  const [heroDisplay, setHeroDisplay] = useState(0);
  const [legendShowCounts, setLegendShowCounts] = useState(false);
  const reduceMotionRef = useRef(false);
  const heroAnimatedRef = useRef(false);

  useEffect(() => {
    let mounted = true;
    AccessibilityInfo.isReduceMotionEnabled().then((enabled) => {
      if (mounted) reduceMotionRef.current = enabled;
    });
    return () => {
      mounted = false;
    };
  }, []);

  const load = async () => {
    const [summaryRes, featuresRes, nonListeningRes] = await Promise.allSettled([
      fetchSummary(),
      fetchFeatures(),
      fetchNonListening(),
    ]);
    if (summaryRes.status === 'fulfilled') {
      setSummary(summaryRes.value);
      setSummaryError(null);
      setLastUpdated(new Date());
    } else {
      console.error('Error loading summary:', summaryRes.reason);
      setSummaryError(summaryRes.reason);
    }
    if (featuresRes.status === 'fulfilled') {
      setFeatures(featuresRes.value);
      setFeaturesError(null);
    } else {
      console.error('Error loading features:', featuresRes.reason);
      setFeaturesError(featuresRes.reason);
    }
    if (nonListeningRes.status === 'fulfilled') {
      setNonListening(nonListeningRes.value);
      setNonListeningError(null);
    } else {
      console.error('Error loading non-listening estimate:', nonListeningRes.reason);
      setNonListening(null);
      setNonListeningError(nonListeningRes.reason);
    }
    setLoading(false);
    setRefreshing(false);
  };

  useEffect(() => {
    load();
  }, []);

  const onRefresh = () => {
    setRefreshing(true);
    load();
  };

  // Hero count-up: animates once from 0 on first load; later updates jump
  const reachable = summary ? Number(summary.reachable) : NaN;
  useEffect(() => {
    if (!Number.isFinite(reachable)) return;
    if (heroAnimatedRef.current || reduceMotionRef.current) {
      heroAnimatedRef.current = true;
      setHeroDisplay(reachable);
      return;
    }
    heroAnimatedRef.current = true;
    const start = Date.now();
    let frame = null;
    const step = () => {
      const t = Math.min(1, (Date.now() - start) / HERO_ANIM_MS);
      const eased = 1 - Math.pow(1 - t, 3);
      setHeroDisplay(Math.round(reachable * eased));
      if (t < 1) {
        frame = requestAnimationFrame(step);
      }
    };
    frame = requestAnimationFrame(step);
    return () => {
      if (frame != null) cancelAnimationFrame(frame);
    };
  }, [reachable]);

  const activeMetric = METRICS.find((m) => m.key === metric) || METRICS[0];

  const sparkData = useMemo(() => {
    const history =
      nonListening && Array.isArray(nonListening.history) ? nonListening.history : [];
    return history.map((h) => ({ t: h && h.day, v: h ? Number(h.seen_clearnet) : null }));
  }, [nonListening]);

  useEffect(() => {
    let cancelled = false;
    setHistoryLoading(true);
    setHistoryError(null);
    fetchHistoryV2(activeMetric.metric, range, activeMetric.share)
      .then((res) => {
        if (cancelled) return;
        setHistory(Array.isArray(res && res.points) ? res.points : []);
        setHistoryGaps(Array.isArray(res && res.gaps) ? res.gaps : []);
        setHistoryLoading(false);
      })
      .catch((err) => {
        if (cancelled) return;
        console.error('Error loading history:', err);
        setHistory(null);
        setHistoryError(err);
        setHistoryLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [activeMetric, range, historyNonce]);

  if (loading) {
    return (
      <View style={styles.center}>
        <ActivityIndicator size="large" color={theme.colors.signal} />
      </View>
    );
  }

  if (!summary && !features) {
    return (
      <SafeAreaView style={styles.container}>
        <View style={styles.header}>
          <Image
            source={require('../../assets/crawly_transparent.png')}
            style={styles.logoImage}
          />
          <View>
            <Text style={styles.logo}>Crawly</Text>
            <Text style={styles.subtitle}>Bitcoin network monitor</Text>
          </View>
        </View>
        <View style={styles.errorContainer}>
          <Text style={styles.errorText}>Couldn't load network data.</Text>
          <TouchableOpacity
            style={styles.retryButton}
            onPress={() => {
              setLoading(true);
              load();
            }}
            accessibilityRole="button"
            accessibilityLabel="Retry loading network data"
          >
            <Text style={styles.retryButtonText}>Retry</Text>
          </TouchableOpacity>
        </View>
      </SafeAreaView>
    );
  }

  const partialFailure =
    (summaryError || featuresError || nonListeningError) &&
    (summary || features || nonListening);

  const estimate = (nonListening && nonListening.estimate) || null;

  const change24h =
    summary && summary.change && summary.change['24h'] != null
      ? Number(summary.change['24h'])
      : null;

  const churn = summary ? summary.churn_24h : null;
  const tiles = [];
  if (churn && Number.isFinite(churn.joined) && Number.isFinite(churn.left)) {
    tiles.push({
      key: 'churn',
      label: 'Last 24 h',
      a11y: `Last 24 h ${formatDelta(churn.joined)} joined, ${formatDelta(-churn.left)} left`,
      value: (
        <View>
          <Text
            style={[
              styles.tileValue,
              { color: churn.joined > 0 ? theme.colors.up : theme.colors.ink2 },
            ]}
          >
            {`${formatDelta(churn.joined)} joined`}
          </Text>
          <Text
            style={[
              styles.tileValue,
              { color: churn.left > 0 ? theme.colors.down : theme.colors.ink2 },
            ]}
          >
            {`${formatDelta(-churn.left)} left`}
          </Text>
        </View>
      ),
    });
  }
  if (features) {
    const sync = features.sync || {};
    let syncedPct = Number(sync.synced_pct);
    if (!Number.isFinite(syncedPct)) {
      const measured = Number(sync.measured);
      const synced = Number(sync.synced);
      syncedPct =
        Number.isFinite(synced) && Number.isFinite(measured) && measured > 0
          ? (synced / measured) * 100
          : NaN;
    }
    tiles.push({
      key: 'synced',
      label: 'At chain tip',
      a11y: `At chain tip ${Number.isFinite(syncedPct) ? formatPct(syncedPct) : '—'}`,
      value: (
        <Text style={styles.tileValue}>
          {Number.isFinite(syncedPct) ? formatPct(syncedPct) : '—'}
        </Text>
      ),
    });
  }
  if (summary && summary.tip_height != null) {
    tiles.push({
      key: 'tip',
      label: 'Chain tip',
      a11y: `Chain tip ${formatNumber(summary.tip_height)}`,
      value: <Text style={styles.tileValue}>#{formatNumber(summary.tip_height)}</Text>,
    });
  }

  const networks = summary ? summary.networks || {} : {};
  const netCounts = NETWORKS.map((n) => ({ ...n, count: Number(networks[n.key]) || 0 }));
  const netTotal = netCounts.reduce((sum, n) => sum + n.count, 0);
  const visibleNetworks = netCounts.filter((n) => n.count > 0);

  const formatHistoryValue = (v) =>
    activeMetric.share ? formatPct(Number(v)) : formatNumber(v);

  return (
    <SafeAreaView style={styles.container}>
      <ScrollView
        contentContainerStyle={styles.content}
        refreshControl={
          <RefreshControl
            refreshing={refreshing}
            onRefresh={onRefresh}
            tintColor={theme.colors.signal}
          />
        }
      >
        <View style={styles.header}>
          <Image
            source={require('../../assets/crawly_transparent.png')}
            style={styles.logoImage}
          />
          <View>
            <Text style={styles.logo}>Crawly</Text>
            <Text style={styles.subtitle}>
              {lastUpdated
                ? `Bitcoin network monitor · Updated ${lastUpdated.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' })}`
                : 'Bitcoin network monitor'}
            </Text>
          </View>
        </View>

        {partialFailure && (
          <Text style={styles.warningText}>Some sections failed to load. Pull down to retry.</Text>
        )}

        {summary && (
          <View style={styles.hero}>
            <Text style={styles.heroLabel}>Reachable nodes</Text>
            <Text style={styles.heroValue}>{formatNumber(heroDisplay)}</Text>
            {change24h != null && Number.isFinite(change24h) && (
              <Text
                style={[
                  styles.heroChange,
                  {
                    color:
                      change24h > 0
                        ? theme.colors.up
                        : change24h < 0
                          ? theme.colors.down
                          : theme.colors.ink2,
                  },
                ]}
              >
                {change24h === 0
                  ? 'No change in 24 h'
                  : `${formatNumber(Math.abs(change24h))} ${change24h > 0 ? 'more' : 'fewer'} than 24 h ago`}
              </Text>
            )}
            <Text style={styles.knownText}>
              {formatNumber(summary.total_known)} known addresses
            </Text>
          </View>
        )}

        {summary && (
          <View style={styles.split}>
            <TouchableOpacity
              activeOpacity={0.7}
              onPress={() => setLegendShowCounts((v) => !v)}
              accessibilityRole="button"
              accessibilityLabel={
                legendShowCounts
                  ? 'Share of nodes per network, showing counts. Tap to show percentages instead.'
                  : 'Share of nodes per network, showing percentages. Tap to show counts instead.'
              }
            >
              <View style={styles.bar}>
                {netTotal > 0 &&
                  visibleNetworks.map((n) => (
                    <View
                      key={n.key}
                      style={{
                        height: '100%',
                        width: `${(n.count / netTotal) * 100}%`,
                        backgroundColor: theme.colors.net[n.key],
                      }}
                    />
                  ))}
              </View>
              <View style={styles.legend}>
                {visibleNetworks.map((n) => {
                  const pct = netTotal > 0 ? formatPct((n.count / netTotal) * 100) : '—';
                  return (
                    <View
                      key={n.key}
                      style={styles.legendItem}
                      accessibilityLabel={`${n.label}: ${formatNumber(n.count)} nodes, ${pct}`}
                    >
                      <View
                        style={[styles.legendDot, { backgroundColor: theme.colors.net[n.key] }]}
                      />
                      <Text style={styles.legendText} numberOfLines={1}>
                        {n.label} {legendShowCounts ? formatNumber(n.count) : pct}
                      </Text>
                    </View>
                  );
                })}
              </View>
            </TouchableOpacity>
          </View>
        )}

        {nonListening && estimate && Number(nonListening.seen_clearnet) > 0 && (
          <View style={styles.nonListening}>
            <Text style={styles.nonListeningTitle}>Nodes that don't accept connections</Text>
            <Text style={styles.nonListeningSeen}>
              At least {formatNumber(nonListening.seen_clearnet)} seen in the last 24 h
            </Text>
            {estimate && (
              <Text style={styles.nonListeningEstimate}>
                Estimated {formatNumber(estimate.low)}–{formatNumber(estimate.high)}
              </Text>
            )}
            <View style={styles.sparkline}>
              <LineChart data={sparkData} height={60} guides={false} />
            </View>
          </View>
        )}

        {tiles.length > 0 && (
          <View style={styles.tilesRow}>
            {tiles.map((tile, index) => (
              <View
                key={tile.key}
                style={[styles.tile, index > 0 && styles.tileDivider]}
                accessibilityLabel={tile.a11y}
              >
                {tile.value}
                <Text style={styles.tileLabel}>{tile.label}</Text>
              </View>
            ))}
          </View>
        )}

        <View style={styles.historyCard}>
          <Text style={styles.historyTitle}>History</Text>
          <View style={styles.chipRow}>
            {METRICS.map((m) => (
              <Chip
                key={m.key}
                label={m.label}
                selected={metric === m.key}
                onPress={() => setMetric(m.key)}
              />
            ))}
          </View>
          <View style={styles.chipRow}>
            {RANGES.map((r) => (
              <Chip
                key={r.key}
                label={r.label}
                selected={range === r.key}
                onPress={() => setRange(r.key)}
              />
            ))}
          </View>
          {historyLoading ? (
            <View style={styles.chartState}>
              <ActivityIndicator size="small" color={theme.colors.signal} />
            </View>
          ) : historyError ? (
            <View style={styles.chartState}>
              <Text style={styles.historyErrorText}>Couldn't load history.</Text>
              <TouchableOpacity
                style={styles.retryButton}
                onPress={() => setHistoryNonce((n) => n + 1)}
                accessibilityRole="button"
                accessibilityLabel="Retry loading history"
              >
                <Text style={styles.retryButtonText}>Retry</Text>
              </TouchableOpacity>
            </View>
          ) : (
            <>
              <LineChart
                data={history || []}
                height={CHART_HEIGHT}
                share={activeMetric.share}
                formatValue={formatHistoryValue}
              />
              {summarizeGaps(historyGaps).map((g) => (
                <Text key={`gap-${g.network}`} style={styles.gapNote}>
                  {`No data ${g.count > 1 ? `${g.count} times, ` : ''}${formatGapDay(g.start)}–${g.end ? formatGapDay(g.end) : 'now'}: ${GAP_NETWORK_TEXT[g.network] || 'Crawly lost part of its connections'} (our outage, not the network's).`}
                </Text>
              ))}
            </>
          )}
        </View>

        <NetworkHealthCard data={features} />

        <TouchableOpacity
          style={styles.blocksCard}
          onPress={() => navigation.navigate('Blocks')}
          accessibilityRole="button"
          accessibilityLabel="Blocks: how fast new blocks spread, and the latest blocks with fees and miners"
        >
          <Text style={styles.blocksTitle}>Blocks</Text>
          <Text style={styles.blocksText}>
            How fast new blocks spread, and the latest blocks with fees and miners.
          </Text>
        </TouchableOpacity>

        <TouchableOpacity
          style={styles.checkNodeButton}
          onPress={() => navigation.navigate('CheckNode')}
          accessibilityRole="button"
          accessibilityLabel="Check node by address"
        >
          <Text style={styles.checkNodeButtonText}>Check node by address</Text>
        </TouchableOpacity>

        <TouchableOpacity
          style={styles.methodologyButton}
          onPress={() => navigation.navigate('Methodology')}
          accessibilityRole="button"
          accessibilityLabel="How is this measured?"
        >
          <Text style={styles.methodologyButtonText}>How is this measured?</Text>
        </TouchableOpacity>
      </ScrollView>
    </SafeAreaView>
  );
};

const makeStyles = (theme) =>
  StyleSheet.create({
    container: {
      flex: 1,
      backgroundColor: theme.colors.paper,
    },
    content: {
      paddingHorizontal: theme.spacing.lg,
      paddingBottom: theme.spacing.xl,
    },
    center: {
      flex: 1,
      justifyContent: 'center',
      alignItems: 'center',
      backgroundColor: theme.colors.paper,
    },
    errorContainer: {
      flex: 1,
      justifyContent: 'center',
      alignItems: 'center',
      padding: theme.spacing.xl,
    },
    errorText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      textAlign: 'center',
      marginBottom: theme.spacing.lg,
    },
    retryButton: {
      backgroundColor: theme.colors.signal,
      borderRadius: theme.radius.pill,
      paddingVertical: theme.spacing.sm,
      paddingHorizontal: theme.spacing.xl,
      minHeight: 44,
      justifyContent: 'center',
    },
    retryButtonText: {
      ...theme.typography.label,
      color: theme.colors.onSignal,
    },
    header: {
      flexDirection: 'row',
      alignItems: 'center',
      paddingTop: theme.spacing.lg,
      paddingBottom: theme.spacing.sm,
      gap: theme.spacing.md,
    },
    logoImage: {
      width: 44,
      height: 44,
      borderRadius: theme.radius.tile,
    },
    logo: {
      fontFamily: theme.fonts.hero,
      fontSize: 24,
      lineHeight: 28,
      color: theme.colors.ink,
    },
    subtitle: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginTop: 2,
    },
    warningText: {
      ...theme.typography.label,
      color: theme.colors.warn,
      marginBottom: theme.spacing.sm,
    },
    hero: {
      marginTop: theme.spacing.xs,
    },
    heroLabel: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginBottom: theme.spacing.sm,
    },
    heroValue: {
      ...theme.typography.hero,
      color: theme.colors.ink,
    },
    heroChange: {
      ...theme.typography.body,
      fontVariant: ['tabular-nums'],
      marginTop: theme.spacing.sm,
    },
    knownText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginTop: theme.spacing.xs,
    },
    nonListening: {
      marginTop: theme.spacing.lg,
    },
    nonListeningTitle: {
      ...theme.typography.section,
      color: theme.colors.ink,
      marginBottom: theme.spacing.sm,
    },
    nonListeningSeen: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      marginBottom: theme.spacing.xs,
    },
    nonListeningEstimate: {
      ...theme.typography.figure,
      color: theme.colors.ink,
    },
    sparkline: {
      marginTop: theme.spacing.sm,
    },
    split: {
      marginTop: theme.spacing.md,
    },
    bar: {
      flexDirection: 'row',
      height: 10,
      borderRadius: 5,
      overflow: 'hidden',
      backgroundColor: theme.colors.line,
    },
    legend: {
      flexDirection: 'row',
      flexWrap: 'wrap',
      rowGap: theme.spacing.xs,
      marginTop: theme.spacing.sm,
    },
    legendItem: {
      width: '50%',
      flexDirection: 'row',
      alignItems: 'center',
      gap: theme.spacing.xs,
    },
    legendDot: {
      width: 8,
      height: 8,
      borderRadius: 4,
    },
    legendText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      fontVariant: ['tabular-nums'],
    },
    tilesRow: {
      flexDirection: 'row',
      marginTop: theme.spacing.lg,
    },
    tile: {
      flex: 1,
      alignItems: 'center',
      paddingHorizontal: theme.spacing.xs,
    },
    tileDivider: {
      borderLeftWidth: 1,
      borderLeftColor: theme.colors.line,
    },
    tileValue: {
      ...theme.typography.figure,
      textAlign: 'center',
    },
    tileLabel: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginTop: theme.spacing.xs,
      textAlign: 'center',
    },
    historyCard: {
      backgroundColor: theme.colors.surface,
      borderRadius: theme.radius.panel,
      borderWidth: 1,
      borderColor: theme.colors.line,
      padding: theme.spacing.lg,
      marginTop: theme.spacing.xl,
    },
    historyTitle: {
      ...theme.typography.section,
      color: theme.colors.ink,
      marginBottom: theme.spacing.sm,
    },
    blocksCard: {
      backgroundColor: theme.colors.surface,
      borderRadius: theme.radius.panel,
      borderWidth: 1,
      borderColor: theme.colors.line,
      padding: theme.spacing.lg,
      marginTop: theme.spacing.xl,
    },
    blocksTitle: {
      ...theme.typography.section,
      color: theme.colors.ink,
      marginBottom: theme.spacing.sm,
    },
    blocksText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
    },
    chipRow: {
      flexDirection: 'row',
      flexWrap: 'wrap',
      gap: theme.spacing.sm,
      marginBottom: theme.spacing.sm,
    },
    chip: {
      minHeight: 36,
      paddingVertical: theme.spacing.sm,
      paddingHorizontal: theme.spacing.md,
      borderRadius: theme.radius.pill,
      borderWidth: 1,
      borderColor: theme.colors.line,
      alignItems: 'center',
      justifyContent: 'center',
    },
    chipActive: {
      backgroundColor: theme.colors.ink,
      borderColor: theme.colors.ink,
    },
    chipText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
    },
    chipTextActive: {
      color: theme.colors.paper,
    },
    chartState: {
      height: CHART_HEIGHT,
      alignItems: 'center',
      justifyContent: 'center',
    },
    gapNote: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginTop: theme.spacing.sm,
    },
    historyErrorText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      textAlign: 'center',
      marginBottom: theme.spacing.md,
    },
    checkNodeButton: {
      backgroundColor: theme.colors.signal,
      borderRadius: theme.radius.pill,
      paddingVertical: theme.spacing.md,
      marginVertical: theme.spacing.lg,
      alignItems: 'center',
      minHeight: 48,
      justifyContent: 'center',
    },
    checkNodeButtonText: {
      fontFamily: theme.fonts.semibold,
      fontSize: 15,
      lineHeight: 20,
      color: theme.colors.onSignal,
    },
    methodologyButton: {
      alignSelf: 'flex-start',
      minHeight: 44,
      justifyContent: 'center',
      marginBottom: theme.spacing.md,
    },
    methodologyButtonText: {
      ...theme.typography.label,
      color: theme.colors.signalText,
    },
  });

export default DashboardScreen;