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
const HERO_ANIM_MS = 600;

const CHANGE_RANGES = ['24h', '7d', '30d'];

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
  const [showMethod, setShowMethod] = useState(false);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [lastUpdated, setLastUpdated] = useState(null);

  const [metric, setMetric] = useState(METRICS[0].key);
  const [range, setRange] = useState('7d');
  const [history, setHistory] = useState(null);
  const [historyNonce, setHistoryNonce] = useState(0);
  const [historyLoading, setHistoryLoading] = useState(true);
  const [historyError, setHistoryError] = useState(null);

  const [heroDisplay, setHeroDisplay] = useState(0);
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

  const churn = summary ? summary.churn_24h : null;
  const tiles = [];
  if (churn && Number.isFinite(churn.joined) && Number.isFinite(churn.left)) {
    tiles.push({
      key: 'churn',
      label: 'Churn 24h',
      a11y: `Churn 24h ${formatDelta(churn.joined)} joined, ${formatDelta(-churn.left)} left`,
      value: (
        <Text style={styles.tileValue}>
          <Text style={{ color: churn.joined > 0 ? theme.colors.up : theme.colors.ink2 }}>
            {formatDelta(churn.joined)}
          </Text>
          <Text style={{ color: theme.colors.ink2 }}> / </Text>
          <Text style={{ color: churn.left > 0 ? theme.colors.down : theme.colors.ink2 }}>
            {formatDelta(-churn.left)}
          </Text>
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
  if (features) {
    const listening = features.listening_nodes;
    const synced = features.sync ? features.sync.synced : null;
    const pct =
      Number.isFinite(listening) && listening > 0 && Number.isFinite(synced)
        ? formatPct((synced / listening) * 100)
        : '—';
    tiles.push({
      key: 'synced',
      label: 'Synced',
      a11y: `Synced ${pct}`,
      value: <Text style={styles.tileValue}>{pct}</Text>,
    });
  }

  const networks = summary ? summary.networks || {} : {};
  const netCounts = NETWORKS.map((n) => ({ ...n, count: Number(networks[n.key]) || 0 }));
  const netTotal = netCounts.reduce((sum, n) => sum + n.count, 0);

  const formatHistoryValue = (v) =>
    activeMetric.share ? `${Number(v).toLocaleString()}%` : Number(v).toLocaleString();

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
            <Text style={styles.subtitle}>Bitcoin network monitor</Text>
          </View>
        </View>

        {summary && lastUpdated && (
          <Text style={styles.updatedText}>
            Updated {lastUpdated.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' })}
          </Text>
        )}

        {partialFailure && (
          <Text style={styles.warningText}>Some sections failed to load. Pull down to retry.</Text>
        )}

        {summary && (
          <View style={styles.hero}>
            <Text style={styles.heroLabel}>Reachable nodes</Text>
            <Text style={styles.heroValue}>{formatNumber(heroDisplay)}</Text>
            <View style={styles.changeRow}>
              {CHANGE_RANGES.map((key) => {
                const value = summary.change ? summary.change[key] : null;
                const color =
                  value == null
                    ? theme.colors.ink2
                    : value > 0
                      ? theme.colors.up
                      : value < 0
                        ? theme.colors.down
                        : theme.colors.ink2;
                return (
                  <View key={key} style={styles.changeItem}>
                    <Text style={[styles.changeValue, { color }]}>{formatDelta(value)}</Text>
                    <Text style={styles.changeRange}>{key}</Text>
                  </View>
                );
              })}
            </View>
            <Text style={styles.knownText}>
              {formatNumber(summary.total_known)} known addresses
            </Text>
            <Text style={styles.knownHint}>
              Addresses heard on the network, including stale and duplicate ones.
            </Text>
          </View>
        )}

        {summary && (
          <View style={styles.split}>
            <View style={styles.bar}>
              {netTotal > 0 &&
                netCounts.map(
                  (n) =>
                    n.count > 0 && (
                      <View
                        key={n.key}
                        style={{
                          height: '100%',
                          width: `${(n.count / netTotal) * 100}%`,
                          backgroundColor: theme.colors.net[n.key],
                        }}
                      />
                    )
                )}
            </View>
            <View style={styles.legend}>
              {netCounts.map((n) => (
                <View key={n.key} style={styles.legendItem}>
                  <View style={[styles.legendDot, { backgroundColor: theme.colors.net[n.key] }]} />
                  <Text style={styles.legendText}>
                    {n.label} {formatNumber(n.count)}
                    {netTotal > 0 ? ` (${formatPct((n.count / netTotal) * 100)})` : ''}
                  </Text>
                </View>
              ))}
            </View>
          </View>
        )}

        {nonListening && estimate && Number(nonListening.seen_clearnet) > 0 && (
          <View style={styles.nonListening}>
            <Text style={styles.nonListeningTitle}>Nodes that don't accept connections</Text>
            <Text style={styles.nonListeningSeen}>
              At least {formatNumber(nonListening.seen_clearnet)} seen in the last 24 h
            </Text>
            <Text style={styles.nonListeningEstimate}>
              Estimated {formatNumber(estimate.low)}–{formatNumber(estimate.high)}
            </Text>
            <View style={styles.sparkline}>
              <LineChart data={sparkData} height={60} guides={false} />
            </View>
            <TouchableOpacity
              style={styles.methodButton}
              onPress={() => setShowMethod((v) => !v)}
              accessibilityRole="button"
              accessibilityLabel="How is this measured?"
              accessibilityState={{ expanded: showMethod }}
            >
              <Text style={styles.methodButtonText}>How is this measured?</Text>
            </TouchableOpacity>
            {showMethod && (
              <View style={styles.methodBody}>
                <Text style={styles.methodText}>{nonListening.method}</Text>
                <Text style={styles.methodText}>
                  Tor and I2P peers arrive anonymously, so they are counted as
                  connections, not nodes.
                </Text>
              </View>
            )}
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
            <LineChart
              data={history || []}
              height={CHART_HEIGHT}
              share={activeMetric.share}
              formatValue={formatHistoryValue}
            />
          )}
        </View>

        <NetworkHealthCard data={features} />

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
      paddingTop: theme.spacing.xl,
      paddingBottom: theme.spacing.md,
      gap: theme.spacing.md,
    },
    logoImage: {
      width: 50,
      height: 50,
      borderRadius: theme.radius.tile,
    },
    logo: {
      fontFamily: theme.fonts.hero,
      fontSize: 28,
      lineHeight: 32,
      color: theme.colors.ink,
    },
    subtitle: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginTop: 2,
    },
    updatedText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginBottom: theme.spacing.sm,
    },
    warningText: {
      ...theme.typography.label,
      color: theme.colors.warn,
      marginBottom: theme.spacing.sm,
    },
    hero: {
      marginTop: theme.spacing.md,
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
    changeRow: {
      flexDirection: 'row',
      gap: theme.spacing.lg,
      marginTop: theme.spacing.sm,
    },
    changeItem: {
      flexDirection: 'row',
      alignItems: 'baseline',
      gap: theme.spacing.xs,
    },
    changeValue: {
      ...theme.typography.label,
      fontVariant: ['tabular-nums'],
    },
    changeRange: {
      ...theme.typography.label,
      color: theme.colors.ink2,
    },
    knownText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginTop: theme.spacing.sm,
    },
    knownHint: {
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
    methodButton: {
      alignSelf: 'flex-start',
      minHeight: 44,
      justifyContent: 'center',
      marginTop: theme.spacing.xs,
    },
    methodButtonText: {
      ...theme.typography.label,
      color: theme.colors.signalText,
    },
    methodBody: {
      marginTop: theme.spacing.sm,
    },
    methodText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      marginBottom: theme.spacing.sm,
    },
    split: {
      marginTop: theme.spacing.lg,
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
      columnGap: theme.spacing.sm,
      rowGap: theme.spacing.xs,
      marginTop: theme.spacing.sm,
    },
    legendItem: {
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
      marginTop: theme.spacing.xl,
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