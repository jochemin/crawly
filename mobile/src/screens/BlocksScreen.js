import React, { useCallback, useEffect, useMemo, useState } from 'react';
import {
  View,
  Text,
  StyleSheet,
  ScrollView,
  RefreshControl,
  ActivityIndicator,
  TouchableOpacity,
  Linking,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { fetchBlocks, fetchPropagation } from '../services/api';
import { useTheme } from '../theme';
import { formatNumber, timeAgo } from '../utils/format';

// Blocks: how fast new blocks reach the nodes Crawly watches, and the latest blocks
// with fees and miners. Data: /api/v2/propagation and /api/v2/blocks.

const BLOCKS_LIMIT = 20;
const ERROR_TEXT = "Couldn't reach the Crawly server. Pull to refresh.";

const RANGES = [
  { days: 1, label: '24 h' },
  { days: 7, label: '7 days' },
  { days: 30, label: '30 days' },
];

const NETWORK_LABELS = { ipv4: 'IPv4', ipv6: 'IPv6', onionv3: 'Tor', i2p: 'I2P', cjdns: 'CJDNS' };
const VANTAGE_LABELS = { main: 'Main server (with Tor)', crawlyback: 'Second server (no Tor)' };

const decimalFormat = new Intl.NumberFormat(undefined, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const seconds = (ms) => (Number.isFinite(ms) ? `${decimalFormat.format(ms / 1000)} s` : '—');
// Fee rates come as whole sat/vB; 0 means "below 1 sat/vB", not free.
const feeRate = (v) => (!Number.isFinite(v) ? '—' : v < 1 ? '<1 sat/vB' : `${formatNumber(v)} sat/vB`);
const btc = (sat) => (Number.isFinite(sat) ? `${new Intl.NumberFormat(undefined, { maximumFractionDigits: 4 }).format(sat / 1e8)} BTC` : '—');

const Chip = ({ label, selected, onPress, styles }) => (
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

// One row of "how long until 90 % of announcements": bar for the median, a lighter bar to p90.
const SpreadRow = ({ label, p50, p90, max, styles }) => {
  const w50 = max > 0 ? Math.max(2, (p50 / max) * 100) : 0;
  const w90 = max > 0 ? Math.max(2, (p90 / max) * 100) : 0;
  return (
    <View style={styles.spreadRow} accessible accessibilityLabel={`${label}: half in ${seconds(p50)}, 90 % in ${seconds(p90)}`}>
      <View style={styles.spreadHead}>
        <Text style={styles.spreadLabel} numberOfLines={1}>{label}</Text>
        <Text style={styles.spreadValue}>{`${seconds(p50)} · ${seconds(p90)}`}</Text>
      </View>
      <View style={styles.track}>
        <View style={[styles.bar90, { width: `${w90}%` }]} />
        <View style={[styles.bar50, { width: `${w50}%` }]} />
      </View>
    </View>
  );
};

const SpreadGroup = ({ title, rows, styles }) => {
  if (!rows.length) return null;
  const max = Math.max(...rows.map((r) => r.p90));
  return (
    <View style={styles.spreadGroup}>
      <Text style={styles.groupTitle}>{title}</Text>
      {rows.map((r) => (
        <SpreadRow key={r.label} {...r} max={max} styles={styles} />
      ))}
    </View>
  );
};

const rowsOf = (list, labelOf) =>
  (Array.isArray(list) ? list : [])
    .filter((r) => r && Number.isFinite(r.p50_ms) && Number.isFinite(r.p90_ms))
    .map((r) => ({ label: labelOf(r), p50: r.p50_ms, p90: r.p90_ms }));

const BlocksScreen = () => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);
  const [blocks, setBlocks] = useState(null);
  const [prop, setProp] = useState(null);
  const [days, setDays] = useState(7);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState(false);
  const [propLoading, setPropLoading] = useState(false);

  const load = useCallback(async (rangeDays) => {
    try {
      const [b, p] = await Promise.all([fetchBlocks(BLOCKS_LIMIT), fetchPropagation(rangeDays)]);
      setBlocks(Array.isArray(b) ? b : []);
      setProp(p && typeof p === 'object' ? p : null);
      setError(false);
    } catch (err) {
      setError(true);
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
  }, []);

  useEffect(() => {
    load(7);
  }, [load]);

  const changeRange = async (d) => {
    if (d === days) return;
    setDays(d);
    setPropLoading(true);
    try {
      setProp(await fetchPropagation(d));
    } catch {
      // keep the previous figures; the next pull-to-refresh retries
    } finally {
      setPropLoading(false);
    }
  };

  const onRefresh = () => {
    setRefreshing(true);
    load(days);
  };

  if (loading) {
    return (
      <SafeAreaView style={styles.container} edges={['bottom']}>
        <View style={styles.center}>
          <ActivityIndicator size="large" color={theme.colors.signal} />
        </View>
      </SafeAreaView>
    );
  }

  const list = Array.isArray(blocks) ? blocks : [];
  const byNetwork = rowsOf(prop?.by_network, (r) => NETWORK_LABELS[r.network] || r.network);
  const bySoftware = rowsOf(prop?.by_software, (r) => r.software);
  const byVantage = rowsOf(prop?.by_vantage, (r) => VANTAGE_LABELS[r.vantage] || r.vantage);
  const overall = prop && Number.isFinite(prop.p50_ms) ? prop : null;

  return (
    <SafeAreaView style={styles.container} edges={['bottom']}>
      <ScrollView
        refreshControl={<RefreshControl refreshing={refreshing} onRefresh={onRefresh} tintColor={theme.colors.signal} />}
        contentContainerStyle={styles.scrollContent}
      >
        {error && (
          <View style={styles.errorContainer}>
            <Text style={styles.errorText}>{ERROR_TEXT}</Text>
          </View>
        )}

        <Text style={styles.sectionTitle}>How fast blocks spread</Text>
        <Text style={styles.intro}>
          When a new block is found, Crawly times how long each node it watches takes to announce it.
          Bars show when half of the announcements arrived and, lighter, 90 % of them.
        </Text>
        <View style={styles.chipRow}>
          {RANGES.map((r) => (
            <Chip key={r.days} label={r.label} selected={days === r.days} onPress={() => changeRange(r.days)} styles={styles} />
          ))}
          {propLoading && <ActivityIndicator size="small" color={theme.colors.signal} />}
        </View>

        <View style={styles.panel}>
          {overall ? (
            <View style={styles.headline}>
              <Text style={styles.big}>{seconds(overall.p50_ms)}</Text>
              <Text style={styles.headlineText}>
                {`for half of the nodes to announce a new block · 90 % within ${seconds(overall.p90_ms)}`}
              </Text>
              {Number.isFinite(prop.blocks) && (
                <Text style={styles.muted}>{`${formatNumber(prop.blocks)} blocks measured`}</Text>
              )}
            </View>
          ) : null}
          <SpreadGroup title="By network" rows={byNetwork} styles={styles} />
          <SpreadGroup title="By software" rows={bySoftware} styles={styles} />
          <SpreadGroup title="By measuring server" rows={byVantage} styles={styles} />
          {!overall && !byNetwork.length && <Text style={styles.muted}>No propagation data yet.</Text>}
        </View>

        <Text style={[styles.sectionTitle, styles.spaced]}>Latest blocks</Text>
        {list.length === 0 ? (
          <Text style={styles.muted}>No blocks yet.</Text>
        ) : (
          <View style={styles.group}>
            {list.map((block, index) => (
              <React.Fragment key={block.hash || String(block.height)}>
                {index > 0 && <View style={styles.separator} />}
                <TouchableOpacity
                  style={styles.row}
                  onPress={() => block.hash && Linking.openURL(`https://mempool.space/block/${block.hash}`)}
                  accessibilityRole="link"
                  accessibilityLabel={`Block ${formatNumber(block.height)} by ${block.miner || 'an unknown miner'}, open in mempool.space`}
                >
                  <View style={styles.rowHead}>
                    <Text style={styles.rowTitle}>{formatNumber(block.height)}</Text>
                    <Text style={styles.muted}>{timeAgo(block.time)}</Text>
                  </View>
                  <Text style={styles.rowDetail}>
                    {`${block.miner || 'Unknown miner'} · ${formatNumber(block.tx_count)} tx · median fee ${feeRate(block.feerate?.p50)} · fees ${btc(block.total_fee_sat)}`}
                  </Text>
                  {block.propagation && Number.isFinite(block.propagation.p50_ms) && (
                    <Text style={styles.rowDetail}>
                      {`Half of nodes in ${seconds(block.propagation.p50_ms)} · 90 % in ${seconds(block.propagation.p90_ms)}`}
                    </Text>
                  )}
                </TouchableOpacity>
              </React.Fragment>
            ))}
          </View>
        )}
        <Text style={[styles.muted, styles.spaced]}>Tap a block to open it in mempool.space.</Text>
      </ScrollView>
    </SafeAreaView>
  );
};

const makeStyles = (theme) =>
  StyleSheet.create({
    container: { flex: 1, backgroundColor: theme.colors.paper },
    center: { flex: 1, justifyContent: 'center', alignItems: 'center' },
    scrollContent: { paddingHorizontal: theme.spacing.lg, paddingTop: theme.spacing.md, paddingBottom: theme.spacing.xl },
    sectionTitle: { ...theme.typography.section, color: theme.colors.ink, marginBottom: theme.spacing.sm },
    spaced: { marginTop: theme.spacing.xl },
    intro: { ...theme.typography.body, color: theme.colors.ink2, marginBottom: theme.spacing.md },
    muted: { ...theme.typography.label, color: theme.colors.ink2 },
    chipRow: { flexDirection: 'row', flexWrap: 'wrap', alignItems: 'center', gap: theme.spacing.sm, marginBottom: theme.spacing.md },
    chip: {
      minHeight: 36, paddingVertical: theme.spacing.sm, paddingHorizontal: theme.spacing.md,
      borderRadius: theme.radius.pill, borderWidth: 1, borderColor: theme.colors.line,
      alignItems: 'center', justifyContent: 'center',
    },
    chipActive: { backgroundColor: theme.colors.ink, borderColor: theme.colors.ink },
    chipText: { ...theme.typography.label, color: theme.colors.ink2 },
    chipTextActive: { color: theme.colors.paper },
    panel: {
      backgroundColor: theme.colors.surface, borderWidth: 1, borderColor: theme.colors.line,
      borderRadius: theme.radius.panel, padding: theme.spacing.lg,
    },
    headline: { marginBottom: theme.spacing.md },
    big: { ...theme.typography.section, fontSize: 32, lineHeight: 38, color: theme.colors.ink, fontVariant: ['tabular-nums'] },
    headlineText: { ...theme.typography.body, color: theme.colors.ink, marginBottom: theme.spacing.xs },
    spreadGroup: { marginTop: theme.spacing.md },
    groupTitle: { ...theme.typography.label, color: theme.colors.ink2, fontWeight: '600', marginBottom: theme.spacing.sm },
    spreadRow: { marginBottom: theme.spacing.sm },
    spreadHead: { flexDirection: 'row', justifyContent: 'space-between', marginBottom: 4 },
    spreadLabel: { ...theme.typography.body, color: theme.colors.ink, flexShrink: 1, marginRight: theme.spacing.sm },
    spreadValue: { ...theme.typography.label, color: theme.colors.ink2, fontVariant: ['tabular-nums'] },
    track: { height: 8, borderRadius: 4, backgroundColor: theme.colors.line, overflow: 'hidden' },
    bar90: { position: 'absolute', left: 0, top: 0, bottom: 0, borderRadius: 4, backgroundColor: theme.colors.signal, opacity: 0.35 },
    bar50: { position: 'absolute', left: 0, top: 0, bottom: 0, borderRadius: 4, backgroundColor: theme.colors.signal },
    group: {
      backgroundColor: theme.colors.surface, borderWidth: 1, borderColor: theme.colors.line,
      borderRadius: theme.radius.list, overflow: 'hidden',
    },
    row: { paddingHorizontal: theme.spacing.md, paddingVertical: theme.spacing.md, minHeight: 56 },
    rowHead: { flexDirection: 'row', justifyContent: 'space-between', alignItems: 'baseline' },
    rowTitle: { ...theme.typography.body, color: theme.colors.ink, fontWeight: '600', fontVariant: ['tabular-nums'] },
    rowDetail: { ...theme.typography.label, color: theme.colors.ink2, fontVariant: ['tabular-nums'], marginTop: theme.spacing.xs },
    separator: { height: 1, backgroundColor: theme.colors.line },
    errorContainer: { paddingVertical: theme.spacing.md, alignItems: 'center' },
    errorText: { ...theme.typography.body, color: theme.colors.down || theme.colors.ink2, textAlign: 'center' },
  });

export default BlocksScreen;
