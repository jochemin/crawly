import React, { useCallback, useEffect, useState } from 'react';
import {
  View,
  Text,
  StyleSheet,
  ScrollView,
  RefreshControl,
  ActivityIndicator,
  TouchableOpacity,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import LineChart from '../components/LineChart';
import { fetchSoftwareV2, fetchHistoryV2 } from '../services/api';
import { colors, spacing, radius, typography } from '../theme';

const TOP_VERSIONS = 10;
const CHART_HEIGHT = 180;

// minHeight 36 + 4pt hitSlop top/bottom => touch target >= 44dp
const HIT_SLOP = { top: 4, bottom: 4, left: 2, right: 2 };

const HISTORY_RANGES = [
  { key: '30d', label: '30D' },
  { key: '90d', label: '90D' },
  { key: '1y', label: '1Y' },
];

const HISTORY_SERIES = [
  {
    key: 'knots',
    label: 'Knots share',
    name: 'Bitcoin Knots',
    metric: 'client:Bitcoin Knots',
    color: colors.chart[1],
  },
  {
    key: 'core',
    label: 'Core share',
    name: 'Bitcoin Core',
    metric: 'client:Bitcoin Core',
    color: colors.chart[0],
  },
];

const formatShare = (value) =>
  Number(value || 0).toLocaleString(undefined, { maximumFractionDigits: 1 });

// Agrupa los conteos por cliente en Bitcoin Core, Bitcoin Knots y el resto.
const buildClientRows = (clients) => {
  const rows = [
    { client: 'Bitcoin Core', nodes: 0, color: colors.chart[0] },
    { client: 'Bitcoin Knots', nodes: 0, color: colors.chart[1] },
    { client: 'Others', nodes: 0, color: colors.textMuted },
  ];
  for (const item of clients) {
    const nodes = Number(item.nodes) || 0;
    const row = rows.find((r) => r.client === item.client);
    if (row) {
      row.nodes += nodes;
    } else {
      rows[2].nodes += nodes;
    }
  }
  return rows;
};

const SoftwareScreen = () => {
  const [data, setData] = useState(null);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState(null);
  const [showAllVersions, setShowAllVersions] = useState(false);

  const [seriesKey, setSeriesKey] = useState(HISTORY_SERIES[0].key);
  const [range, setRange] = useState(HISTORY_RANGES[0].key);
  const [historyPoints, setHistoryPoints] = useState([]);
  const [historyLoading, setHistoryLoading] = useState(true);
  const [historyError, setHistoryError] = useState(null);

  const loadSoftware = async () => {
    try {
      const result = await fetchSoftwareV2();
      setData(result);
      setError(null);
    } catch (err) {
      console.error('Error loading software data:', err);
      setError(err);
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
  };

  const loadHistory = useCallback(async (series, rangeKey) => {
    setHistoryLoading(true);
    setHistoryError(null);
    try {
      const result = await fetchHistoryV2(series.metric, rangeKey, true);
      const points = Array.isArray(result && result.points)
        ? result.points.filter((point) => point && point.v != null)
        : [];
      setHistoryPoints(points);
    } catch (err) {
      console.error('Error loading software history:', err);
      setHistoryError(err);
      setHistoryPoints([]);
    } finally {
      setHistoryLoading(false);
    }
  }, []);

  useEffect(() => {
    loadSoftware();
  }, []);

  useEffect(() => {
    const series = HISTORY_SERIES.find((s) => s.key === seriesKey) || HISTORY_SERIES[0];
    loadHistory(series, range);
  }, [seriesKey, range, loadHistory]);

  const onRefresh = () => {
    setRefreshing(true);
    loadSoftware();
    const series = HISTORY_SERIES.find((s) => s.key === seriesKey) || HISTORY_SERIES[0];
    loadHistory(series, range);
  };

  if (loading) {
    return (
      <SafeAreaView style={styles.container}>
        <View style={styles.center}>
          <ActivityIndicator size="large" color={colors.accent} />
        </View>
      </SafeAreaView>
    );
  }

  if (error && !data) {
    return (
      <SafeAreaView style={styles.container}>
        <View style={styles.errorContainer}>
          <Text style={styles.errorText}>Could not load software data.</Text>
          <TouchableOpacity
            style={styles.retryButton}
            onPress={loadSoftware}
            accessibilityRole="button"
            accessibilityLabel="Retry"
          >
            <Text style={styles.retryButtonText}>Retry</Text>
          </TouchableOpacity>
        </View>
      </SafeAreaView>
    );
  }

  const reachable = Number(data && data.reachable) || 0;
  const clients = Array.isArray(data && data.clients) ? data.clients : [];
  const versions = Array.isArray(data && data.versions) ? data.versions : [];
  const coreMajors = Array.isArray(data && data.core_majors) ? data.core_majors : [];
  const coreLatestMajor =
    data && data.core_latest_major != null ? Number(data.core_latest_major) : null;
  const coreEolShare = Number(data && data.core_eol_share) || 0;

  const clientRows = buildClientRows(clients);
  const clientTotal = clientRows.reduce((sum, row) => sum + row.nodes, 0);
  const maxClientShare = clientRows.reduce(
    (max, row) => Math.max(max, clientTotal > 0 ? (row.nodes / clientTotal) * 100 : 0),
    0
  );
  const maxMajorShare = coreMajors.reduce(
    (max, item) => Math.max(max, Number(item.share) || 0),
    0
  );
  const maxVersionShare = versions.reduce(
    (max, item) => Math.max(max, Number(item.share) || 0),
    0
  );
  const visibleVersions = showAllVersions
    ? versions
    : versions.slice(0, TOP_VERSIONS);

  const series = HISTORY_SERIES.find((s) => s.key === seriesKey) || HISTORY_SERIES[0];

  const renderBar = (share, maxShare, color, trackStyle, fillStyle) => (
    <View style={trackStyle}>
      <View
        style={[
          fillStyle,
          {
            width: `${maxShare > 0
              ? Math.min(((Number(share) || 0) / maxShare) * 100, 100)
              : 0}%`,
            backgroundColor: color,
          },
        ]}
      />
    </View>
  );

  const renderClientRow = (row) => {
    const share = clientTotal > 0 ? (row.nodes / clientTotal) * 100 : 0;
    return (
      <View key={row.client} style={styles.row}>
        <View style={styles.rowContent}>
          <View style={styles.rowHeader}>
            <View style={styles.legend}>
              <View style={[styles.legendDot, { backgroundColor: row.color }]} />
              <Text style={styles.rowTitle} numberOfLines={1}>
                {row.client}
              </Text>
            </View>
            <Text style={styles.rowValue}>
              {row.nodes.toLocaleString()} · {formatShare(share)}%
            </Text>
          </View>
          {renderBar(share, maxClientShare, row.color, styles.barTrack, styles.barFill)}
        </View>
      </View>
    );
  };

  const renderMajorRow = (item) => {
    const major = Number(item.major);
    const isLatest = coreLatestMajor != null && major === coreLatestMajor;
    return (
      <View key={`major-${item.major}`} style={styles.row}>
        <View style={styles.rowContent}>
          <View style={styles.rowHeader}>
            <View style={styles.legend}>
              <Text style={styles.rowTitle} numberOfLines={1}>
                v{item.major}
              </Text>
              {isLatest && (
                <View style={styles.latestBadge}>
                  <Text style={styles.latestBadgeText}>Latest</Text>
                </View>
              )}
            </View>
            <Text style={styles.rowValue}>
              {(item.nodes || 0).toLocaleString()} · {formatShare(item.share)}%
            </Text>
          </View>
          {renderBar(
            item.share,
            maxMajorShare,
            isLatest ? colors.accent : colors.info,
            styles.barTrack,
            styles.barFill
          )}
        </View>
      </View>
    );
  };

  const renderVersionRow = (item) => {
    const title = item.version ? `${item.client} ${item.version}` : item.client || 'Unknown';
    return (
      <View key={`${item.client}-${item.version}`} style={styles.row}>
        <View style={styles.rowContent}>
          <View style={styles.rowHeader}>
            <Text style={styles.rowTitle} numberOfLines={1} ellipsizeMode="tail">
              {title}
            </Text>
            <Text style={styles.rowValue}>
              {(item.nodes || 0).toLocaleString()} · {formatShare(item.share)}%
            </Text>
          </View>
          {renderBar(
            item.share,
            maxVersionShare,
            colors.info,
            styles.thinBarTrack,
            styles.thinBarFill
          )}
        </View>
      </View>
    );
  };

  return (
    <SafeAreaView style={styles.container}>
      <ScrollView
        refreshControl={
          <RefreshControl
            refreshing={refreshing}
            onRefresh={onRefresh}
            tintColor={colors.accent}
          />
        }
        contentContainerStyle={styles.scrollContent}
      >
        {error && data && (
          <Text style={styles.warningText}>
            Showing cached data – refresh failed
          </Text>
        )}

        <View style={styles.card}>
          <Text style={styles.cardTitle}>Clients</Text>
          {reachable === 0 ? (
            <Text style={styles.emptyText}>No software data available yet.</Text>
          ) : (
            clientRows.map(renderClientRow)
          )}
        </View>

        <View style={styles.card}>
          <Text style={styles.cardTitle}>Bitcoin Core versions</Text>
          {coreMajors.length === 0 ? (
            <Text style={styles.emptyText}>No Bitcoin Core version data yet.</Text>
          ) : (
            <>
              {coreMajors.map(renderMajorRow)}
              {coreEolShare > 0 && (
                <View style={styles.warningCallout}>
                  <Text style={styles.warningCalloutText}>
                    ⚠️ {formatShare(coreEolShare)}% of reachable nodes run a Bitcoin
                    Core version that no longer gets security fixes
                  </Text>
                </View>
              )}
            </>
          )}
        </View>

        <View style={styles.card}>
          <Text style={styles.cardTitle}>Top versions</Text>
          {versions.length === 0 ? (
            <Text style={styles.emptyText}>No version data available yet.</Text>
          ) : (
            <>
              {visibleVersions.map(renderVersionRow)}
              {versions.length > TOP_VERSIONS && (
                <TouchableOpacity
                  style={styles.toggleButton}
                  onPress={() => setShowAllVersions((prev) => !prev)}
                  accessibilityRole="button"
                  accessibilityLabel={
                    showAllVersions
                      ? `Show only the top ${TOP_VERSIONS} versions`
                      : `Show all ${versions.length} versions`
                  }
                >
                  <Text style={styles.toggleText}>
                    {showAllVersions
                      ? 'Show less'
                      : `Show all (${versions.length.toLocaleString()})`}
                  </Text>
                </TouchableOpacity>
              )}
            </>
          )}
        </View>

        <View style={styles.card}>
          <Text style={styles.cardTitle}>Share history</Text>
          <View style={styles.chipRow}>
            {HISTORY_SERIES.map((option) => (
              <TouchableOpacity
                key={option.key}
                style={[styles.chip, seriesKey === option.key && styles.chipActive]}
                onPress={() => setSeriesKey(option.key)}
                hitSlop={HIT_SLOP}
                accessibilityRole="button"
                accessibilityLabel={option.label}
                accessibilityState={{ selected: seriesKey === option.key }}
              >
                <Text
                  style={[
                    styles.chipText,
                    seriesKey === option.key && styles.chipTextActive,
                  ]}
                >
                  {option.label}
                </Text>
              </TouchableOpacity>
            ))}
          </View>
          <View style={styles.chipRow}>
            {HISTORY_RANGES.map((option) => (
              <TouchableOpacity
                key={option.key}
                style={[styles.chip, range === option.key && styles.chipActive]}
                onPress={() => setRange(option.key)}
                hitSlop={HIT_SLOP}
                accessibilityRole="button"
                accessibilityLabel={option.label}
                accessibilityState={{ selected: range === option.key }}
              >
                <Text
                  style={[
                    styles.chipText,
                    range === option.key && styles.chipTextActive,
                  ]}
                >
                  {option.label}
                </Text>
              </TouchableOpacity>
            ))}
          </View>
          {historyLoading ? (
            <View style={styles.chartState}>
              <ActivityIndicator size="small" color={colors.accent} />
            </View>
          ) : historyError ? (
            <View style={styles.chartState}>
              <Text style={styles.errorText}>Could not load history.</Text>
              <TouchableOpacity
                style={styles.retryButton}
                onPress={() => loadHistory(series, range)}
                accessibilityRole="button"
                accessibilityLabel="Retry loading history"
              >
                <Text style={styles.retryButtonText}>Retry</Text>
              </TouchableOpacity>
            </View>
          ) : historyPoints.length === 0 ? (
            <View style={styles.chartState}>
              <Text style={styles.emptyText}>No data for this period</Text>
            </View>
          ) : (
            <LineChart
              series={[
                {
                  name: series.name,
                  color: series.color,
                  values: historyPoints.map((point) => Number(point.v)),
                },
              ]}
              timestamps={historyPoints.map((point) => point.t)}
              height={CHART_HEIGHT}
              range={range}
              formatValue={(value) => `${formatShare(value)}%`}
            />
          )}
        </View>
      </ScrollView>
    </SafeAreaView>
  );
};

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: colors.bg,
  },
  center: {
    flex: 1,
    justifyContent: 'center',
    alignItems: 'center',
  },
  errorContainer: {
    flex: 1,
    justifyContent: 'center',
    alignItems: 'center',
    padding: spacing.xl,
  },
  errorText: {
    ...typography.body,
    color: colors.textSecondary,
    textAlign: 'center',
    marginBottom: spacing.md,
  },
  retryButton: {
    backgroundColor: colors.accent,
    borderRadius: radius.lg,
    paddingVertical: spacing.md,
    paddingHorizontal: spacing.xxl,
    minHeight: 44,
    justifyContent: 'center',
  },
  retryButtonText: {
    ...typography.h3,
    color: colors.accentText,
  },
  scrollContent: {
    padding: spacing.lg,
    paddingBottom: spacing.xxl,
  },
  warningText: {
    ...typography.caption,
    color: colors.accent,
    textAlign: 'center',
    marginBottom: spacing.sm,
  },
  card: {
    backgroundColor: colors.surface,
    borderRadius: radius.lg,
    borderWidth: 1,
    borderColor: colors.border,
    padding: spacing.lg,
    marginBottom: spacing.lg,
  },
  cardTitle: {
    ...typography.h3,
    color: colors.text,
    marginBottom: spacing.md,
  },
  emptyText: {
    ...typography.body,
    color: colors.textMuted,
    textAlign: 'center',
    paddingVertical: spacing.lg,
  },
  row: {
    paddingVertical: spacing.md,
  },
  rowContent: {
    flex: 1,
  },
  rowHeader: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    gap: spacing.md,
    marginBottom: spacing.xs,
  },
  legend: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: spacing.sm,
    flex: 1,
  },
  legendDot: {
    width: 10,
    height: 10,
    borderRadius: radius.pill,
  },
  rowTitle: {
    ...typography.body,
    color: colors.text,
    flexShrink: 1,
  },
  rowValue: {
    ...typography.caption,
    color: colors.textSecondary,
    fontVariant: ['tabular-nums'],
  },
  latestBadge: {
    backgroundColor: colors.accent,
    borderRadius: radius.pill,
    paddingHorizontal: spacing.sm,
    paddingVertical: 2,
  },
  latestBadgeText: {
    ...typography.caption,
    color: colors.accentText,
    fontWeight: '700',
  },
  barTrack: {
    height: 8,
    borderRadius: radius.pill,
    backgroundColor: colors.surfaceAlt,
    overflow: 'hidden',
  },
  barFill: {
    height: '100%',
    borderRadius: radius.pill,
  },
  thinBarTrack: {
    height: 4,
    borderRadius: radius.pill,
    backgroundColor: colors.surfaceAlt,
    overflow: 'hidden',
  },
  thinBarFill: {
    height: '100%',
    borderRadius: radius.pill,
  },
  warningCallout: {
    marginTop: spacing.md,
    borderRadius: radius.sm,
    borderWidth: 1,
    borderColor: colors.warning,
    backgroundColor: 'rgba(210, 153, 34, 0.12)',
    padding: spacing.md,
  },
  warningCalloutText: {
    ...typography.caption,
    color: colors.warning,
    lineHeight: 18,
  },
  toggleButton: {
    minHeight: 44,
    justifyContent: 'center',
    alignItems: 'center',
    marginTop: spacing.sm,
  },
  toggleText: {
    ...typography.h3,
    color: colors.info,
  },
  chipRow: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: spacing.sm,
    marginBottom: spacing.md,
  },
  chip: {
    minHeight: 36,
    paddingHorizontal: spacing.lg,
    paddingVertical: spacing.sm,
    borderRadius: radius.pill,
    backgroundColor: colors.surfaceAlt,
    borderWidth: 1,
    borderColor: colors.border,
    alignItems: 'center',
    justifyContent: 'center',
  },
  chipActive: {
    backgroundColor: colors.accent,
    borderColor: colors.accent,
  },
  chipText: {
    ...typography.caption,
    color: colors.textMuted,
    fontWeight: '600',
  },
  chipTextActive: {
    color: colors.accentText,
  },
  chartState: {
    height: CHART_HEIGHT,
    alignItems: 'center',
    justifyContent: 'center',
    padding: spacing.md,
  },
});

export default SoftwareScreen;