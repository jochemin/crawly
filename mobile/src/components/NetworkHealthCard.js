import React, { useMemo } from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { useTheme } from '../theme';
import { formatNumber, formatPct } from '../utils/format';

const toPct = (part, total) => (total > 0 ? (part / total) * 100 : 0);
const fmtPct = (part, total) => formatPct(toPct(part, total));

const MetricTile = ({ label, value, sub, isFirst }) => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);

  return (
    <View
      style={[styles.tile, !isFirst && styles.tileDivider]}
      accessibilityLabel={`${label} ${value}`}
    >
      <Text style={styles.tileValue}>{value}</Text>
      {sub ? <Text style={styles.tileSub}>{sub}</Text> : null}
      <Text style={styles.tileLabel}>{label}</Text>
    </View>
  );
};

const LegendItem = ({ color, label, value, pct, theme }) => {
  const styles = useMemo(() => makeStyles(theme), [theme]);
  return (
    <View style={styles.legendItem}>
      <View style={[styles.legendDot, { backgroundColor: color }]} />
      <Text style={styles.legendText}>
        {label} {formatNumber(value)} ({pct})
      </Text>
    </View>
  );
};

const NetworkHealthCard = ({ data }) => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);

  if (!data) return null;

  const services = data.services || {};
  const sync = data.sync || {};
  const total = data.listening_nodes || 0;
  const full = services.full_archive || 0;
  const pruned = services.pruned || 0;
  const stackedTotal = full + pruned;
  const fullWidth = stackedTotal > 0 ? (full / stackedTotal) * 100 : 0;
  const prunedWidth = stackedTotal > 0 ? (pruned / stackedTotal) * 100 : 0;

  let syncedPct = Number(sync.synced_pct);
  if (!Number.isFinite(syncedPct)) {
    const measured = Number(sync.measured);
    const synced = Number(sync.synced);
    syncedPct =
      Number.isFinite(synced) && Number.isFinite(measured) && measured > 0
        ? (synced / measured) * 100
        : NaN;
  }

  return (
    <View style={styles.card}>
      <Text style={styles.title} maxFontSizeMultiplier={1.4}>Network health</Text>

      <Text style={styles.tipText}>
        Chain tip ≈ #{formatNumber(data.tip_height)}
      </Text>

      <View style={styles.bar}>
        {full > 0 && (
          <View style={[styles.barFill, { width: `${fullWidth}%`, backgroundColor: theme.colors.up }]} />
        )}
        {pruned > 0 && (
          <View style={[styles.barFill, { width: `${prunedWidth}%`, backgroundColor: theme.colors.warn }]} />
        )}
      </View>
      <View style={styles.legend}>
        <LegendItem color={theme.colors.up} label="Full archive" value={full} pct={fmtPct(full, stackedTotal)} theme={theme} />
        <LegendItem color={theme.colors.warn} label="Pruned" value={pruned} pct={fmtPct(pruned, stackedTotal)} theme={theme} />
      </View>

      <View style={styles.tilesRow}>
        <MetricTile
          label="Encrypted P2P (BIP324)"
          value={formatPct(data.v2_transport_share || 0)}
          sub={`${formatNumber(services.p2p_v2 || 0)} / ${formatNumber(total)}`}
          isFirst
        />
        <MetricTile
          label="Compact filters (BIP157)"
          value={fmtPct(services.compact_filters || 0, total)}
          sub={`${formatNumber(services.compact_filters || 0)} / ${formatNumber(total)}`}
        />
        <MetricTile
          label="At chain tip"
          value={Number.isFinite(syncedPct) ? formatPct(syncedPct) : '—'}
          sub={`${formatNumber(sync.synced)} / ${formatNumber(sync.measured)}`}
        />
      </View>

      <Text style={styles.note}>Heights are reported at connection time; approximate.</Text>
    </View>
  );
};

const makeStyles = (theme) =>
  StyleSheet.create({
    card: {
      backgroundColor: theme.colors.surface,
      borderRadius: theme.radius.panel,
      borderWidth: 1,
      borderColor: theme.colors.line,
      padding: theme.spacing.lg,
      marginVertical: theme.spacing.sm,
    },
    title: {
      ...theme.typography.section,
      color: theme.colors.ink,
      marginBottom: theme.spacing.sm,
    },
    tipText: {
      fontFamily: theme.fonts.figure,
      fontSize: 15,
      lineHeight: 20,
      fontVariant: ['tabular-nums'],
      color: theme.colors.ink2,
      marginBottom: theme.spacing.md,
    },
    bar: {
      flexDirection: 'row',
      height: 4,
      borderRadius: 2,
      overflow: 'hidden',
      backgroundColor: theme.colors.line,
      marginBottom: theme.spacing.sm,
    },
    barFill: {
      height: '100%',
    },
    legend: {
      flexDirection: 'row',
      justifyContent: 'space-between',
      marginBottom: theme.spacing.lg,
      gap: theme.spacing.sm,
    },
    legendItem: {
      flexDirection: 'row',
      alignItems: 'center',
      gap: theme.spacing.xs,
      flexShrink: 1,
    },
    legendDot: {
      width: 8,
      height: 8,
      borderRadius: 4,
    },
    legendText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      flexShrink: 1,
      fontVariant: ['tabular-nums'],
    },
    tilesRow: {
      flexDirection: 'row',
      marginBottom: theme.spacing.md,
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
      fontFamily: theme.fonts.figure,
      fontSize: 17,
      lineHeight: 22,
      fontVariant: ['tabular-nums'],
      color: theme.colors.ink,
    },
    tileSub: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginTop: 2,
      fontVariant: ['tabular-nums'],
    },
    tileLabel: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      textAlign: 'center',
      marginTop: theme.spacing.xs,
    },
    note: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      textAlign: 'center',
    },
  });

export default NetworkHealthCard;