import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { colors, spacing, radius, typography, card } from '../theme';

const toPct = (part, total) => (total > 0 ? (part / total) * 100 : 0);
const fmtPct = (part, total) => `${toPct(part, total).toFixed(1)}%`;

const MetricTile = ({ label, value, sub }) => (
  <View style={styles.tile} accessibilityLabel={`${label} ${value}`}>
    <Text style={styles.tileValue}>{value}</Text>
    {sub ? <Text style={styles.tileSub}>{sub}</Text> : null}
    <Text style={styles.tileLabel}>{label}</Text>
  </View>
);

const LegendItem = ({ color, label, value, pct }) => (
  <View style={styles.legendItem}>
    <View style={[styles.legendDot, { backgroundColor: color }]} />
    <Text style={styles.legendText} numberOfLines={1} adjustsFontSizeToFit={true}>
      {label} {value.toLocaleString()} ({pct})
    </Text>
  </View>
);

const NetworkHealthCard = ({ data }) => {
  if (!data) return null;

  const services = data.services || {};
  const sync = data.sync || {};
  const total = data.listening_nodes || 0;
  const full = services.full_archive || 0;
  const pruned = services.pruned || 0;
  const stackedTotal = full + pruned;
  const fullWidth = stackedTotal > 0 ? (full / stackedTotal) * 100 : 0;
  const prunedWidth = stackedTotal > 0 ? (pruned / stackedTotal) * 100 : 0;

  return (
    <View style={styles.card}>
      <Text style={styles.title}>Network Health</Text>

      <Text style={styles.tipText}>
        Chain tip ≈ #{data.tip_height != null ? data.tip_height.toLocaleString() : 'n/a'}
      </Text>

      <View style={styles.bar}>
        {full > 0 && (
          <View style={[styles.barFill, { width: `${fullWidth}%`, backgroundColor: colors.success }]} />
        )}
        {pruned > 0 && (
          <View style={[styles.barFill, { width: `${prunedWidth}%`, backgroundColor: colors.warning }]} />
        )}
      </View>
      <View style={styles.legend}>
        <LegendItem color={colors.success} label="Full archive" value={full} pct={fmtPct(full, stackedTotal)} />
        <LegendItem color={colors.warning} label="Pruned" value={pruned} pct={fmtPct(pruned, stackedTotal)} />
      </View>

      <View style={styles.tilesRow}>
        <MetricTile
          label="Encrypted P2P (BIP324)"
          value={`${(data.v2_transport_share || 0).toFixed(1)}%`}
          sub={`${(services.p2p_v2 || 0).toLocaleString()} / ${total.toLocaleString()}`}
        />
        <MetricTile
          label="Compact filters (BIP157)"
          value={fmtPct(services.compact_filters || 0, total)}
          sub={`${(services.compact_filters || 0).toLocaleString()} / ${total.toLocaleString()}`}
        />
        <MetricTile
          label="Synced"
          value={fmtPct(sync.synced || 0, total)}
          sub={`${(sync.synced || 0).toLocaleString()} / ${total.toLocaleString()}`}
        />
      </View>

      <Text style={styles.note}>Heights are reported at connection time; approximate.</Text>
    </View>
  );
};

const styles = StyleSheet.create({
  card: {
    ...card,
    padding: spacing.xl,
    margin: spacing.lg,
    elevation: 4,
    shadowColor: '#000',
    shadowOffset: { width: 0, height: 2 },
    shadowOpacity: 0.3,
    shadowRadius: 4,
  },
  title: {
    ...typography.h2,
    color: colors.text,
    marginBottom: spacing.md,
  },
  tipText: {
    ...typography.h3,
    color: colors.textSecondary,
    marginBottom: spacing.md,
  },
  bar: {
    flexDirection: 'row',
    height: 10,
    borderRadius: radius.sm,
    overflow: 'hidden',
    backgroundColor: colors.border,
    marginBottom: spacing.sm,
  },
  barFill: {
    height: '100%',
  },
  legend: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    marginBottom: spacing.lg,
    gap: spacing.sm,
  },
  legendItem: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: spacing.xs,
    flexShrink: 1,
  },
  legendDot: {
    width: 10,
    height: 10,
    borderRadius: 5,
  },
  legendText: {
    ...typography.caption,
    color: colors.textSecondary,
    flexShrink: 1,
  },
  tilesRow: {
    flexDirection: 'row',
    gap: spacing.sm,
    marginBottom: spacing.md,
  },
  tile: {
    flex: 1,
    backgroundColor: colors.surfaceAlt,
    borderRadius: radius.md,
    padding: spacing.md,
    alignItems: 'center',
  },
  tileValue: {
    color: colors.accent,
    fontSize: 18,
    fontWeight: 'bold',
    fontVariant: ['tabular-nums'],
  },
  tileSub: {
    ...typography.caption,
    color: colors.textMuted,
    marginTop: 2,
  },
  tileLabel: {
    ...typography.caption,
    color: colors.textSecondary,
    textAlign: 'center',
    marginTop: spacing.xs,
  },
  note: {
    ...typography.caption,
    color: colors.textMuted,
    textAlign: 'center',
  },
});

export default NetworkHealthCard;