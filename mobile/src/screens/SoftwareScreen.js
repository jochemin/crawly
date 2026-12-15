import React, { useCallback, useEffect, useState, useMemo } from 'react';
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
import { useTheme } from '../theme';

const TOP_VERSIONS = 10;
const CHART_HEIGHT = 180;

// minHeight 36 + 4pt hitSlop top/bottom => touch target >= 44dp
const HIT_SLOP = { top: 4, bottom: 4, left: 2, right: 2 };

const HISTORY_RANGES = [
  { key: '30d', label: '30d' },
  { key: '90d', label: '90d' },
  { key: '1y', label: '1y' },
];

const HISTORY_SERIES = [
  {
    key: 'knots',
    label: 'Knots share',
    name: 'Bitcoin Knots',
    metric: 'client:Bitcoin Knots',
    colorIndex: 1,
  },
  {
    key: 'core',
    label: 'Core share',
    name: 'Bitcoin Core',
    metric: 'client:Bitcoin Core',
    colorIndex: 0,
  },
];

const formatShare = (value) =>
  Number(value || 0).toLocaleString(undefined, { maximumFractionDigits: 1 });

// Agrupa los conteos por cliente en Bitcoin Core, Bitcoin Knots y el resto.
const buildClientRows = (clients, palette) => {
  const rows = [
    { client: 'Bitcoin Core', nodes: 0, color: palette.chart[0] },
    { client: 'Bitcoin Knots', nodes: 0, color: palette.chart[1] },
    { client: 'Others', nodes: 0, color: palette.ink2 },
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
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);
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
          <ActivityIndicator size="large" color={theme.colors.signal} />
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
            accessibilityLabel="Retry loading software data"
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

  const clientRows = buildClientRows(clients, theme.colors);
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
  const seriesColor = theme.colors.chart[series.colorIndex];

  const renderBar = (share, maxShare, color) => (
    <View style={styles.barTrack}>
      <View
        style={[
          styles.barFill,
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
        {renderBar(share, maxClientShare, row.color)}
      </View>
    );
  };

  const renderMajorRow = (item) => {
    const major = Number(item.major);
    const isLatest = coreLatestMajor != null && major === coreLatestMajor;
    return (
      <View key={`major-${item.major}`} style={styles.row}>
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
          isLatest ? theme.colors.signal : theme.colors.net.ipv4
        )}
      </View>
    );
  };

  const renderVersionRow = (item) => {
    const title = item.version ? `${item.client} ${item.version}` : item.client || 'Unknown';
    return (
      <View key={`${item.client}-${item.version}`} style={styles.row}>
        <View style={styles.rowHeader}>
          <Text style={styles.rowTitle} numberOfLines={1} ellipsizeMode="tail">
            {title}
          </Text>
          <Text style={styles.rowValue}>
            {(item.nodes || 0).toLocaleString()} · {formatShare(item.share)}%
          </Text>
        </View>
        {renderBar(item.share, maxVersionShare, theme.colors.net.ipv4)}
      </View>
    );
  };

  const renderSection = (title, body) => (
    <>
      <Text style={styles.sectionTitle}>{title}</Text>
      <View style={styles.group}>
        {body}
      </View>
    </>
  );

  return (
    <SafeAreaView style={styles.container}>
      <ScrollView
        refreshControl={
          <RefreshControl
            refreshing={refreshing}
            onRefresh={onRefresh}
            tintColor={theme.colors.signal}
          />
        }
        contentContainerStyle={styles.scrollContent}
      >
        {error && data && (
          <Text style={styles.warningText}>
            Showing cached data – refresh failed
          </Text>
        )}

        {renderSection(
          'Clients',
          reachable === 0 ? (
            <View style={styles.emptyWrap}>
              <Text style={styles.emptyText}>No software data available yet.</Text>
            </View>
          ) : (
            clientRows.map((row, index) => (
              <View key={row.client}>
                {index > 0 && <View style={styles.separator} />}
                {renderClientRow(row)}
              </View>
            ))
          )
        )}

        {renderSection(
          'Bitcoin Core versions',
          coreMajors.length === 0 ? (
            <View style={styles.emptyWrap}>
              <Text style={styles.emptyText}>No Bitcoin Core version data yet.</Text>
            </View>
          ) : (
            <>
              {coreMajors.map((item, index) => (
                <View key={`major-${item.major}`}>
                  {index > 0 && <View style={styles.separator} />}
                  {renderMajorRow(item)}
                </View>
              ))}
              {coreEolShare > 0 && (
                <View style={styles.warningWrap}>
                  <View style={styles.warningCallout}>
                    <Text style={styles.warningCalloutText}>
                      {formatShare(coreEolShare)}% of reachable nodes run a Bitcoin
                      Core version that no longer gets security fixes
                    </Text>
                  </View>
                </View>
              )}
            </>
          )
        )}

        {renderSection(
          'Top versions',
          versions.length === 0 ? (
            <View style={styles.emptyWrap}>
              <Text style={styles.emptyText}>No version data available yet.</Text>
            </View>
          ) : (
            <>
              {visibleVersions.map((item, index) => (
                <View key={`${item.client}-${item.version}`}>
                  {index > 0 && <View style={styles.separator} />}
                  {renderVersionRow(item)}
                </View>
              ))}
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
          )
        )}

        <Text style={styles.sectionTitle}>Share history</Text>

        <View style={styles.group}>
          <View style={styles.chipWrap}>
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
          </View>
          {historyLoading ? (
            <View style={styles.chartState}>
              <ActivityIndicator size="small" color={theme.colors.signal} />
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
                  color: seriesColor,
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

const makeStyles = (theme) =>
  StyleSheet.create({
    container: {
      flex: 1,
      backgroundColor: theme.colors.paper,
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
      marginBottom: theme.spacing.md,
    },
    retryButton: {
      minHeight: 44,
      justifyContent: 'center',
      alignItems: 'center',
      backgroundColor: theme.colors.signal,
      borderRadius: theme.radius.pill,
      paddingHorizontal: theme.spacing.xl,
    },
    retryButtonText: {
      fontFamily: theme.fonts.semibold,
      fontSize: 15,
      lineHeight: 20,
      color: theme.colors.onSignal,
    },
    scrollContent: {
      paddingHorizontal: theme.spacing.lg,
      paddingTop: theme.spacing.md,
      paddingBottom: theme.spacing.xl,
    },
    warningText: {
      ...theme.typography.label,
      color: theme.colors.warn,
      textAlign: 'center',
      marginBottom: theme.spacing.sm,
    },
    sectionTitle: {
      ...theme.typography.section,
      color: theme.colors.ink,
      marginTop: theme.spacing.xl,
      marginBottom: theme.spacing.sm,
    },
    group: {
      backgroundColor: theme.colors.surface,
      borderWidth: 1,
      borderColor: theme.colors.line,
      borderRadius: theme.radius.list,
      overflow: 'hidden',
    },
    emptyWrap: {
      paddingVertical: theme.spacing.lg,
      paddingHorizontal: theme.spacing.md,
      alignItems: 'center',
    },
    emptyText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      textAlign: 'center',
    },
    separator: {
      height: 1,
      backgroundColor: theme.colors.line,
    },
    row: {
      paddingHorizontal: theme.spacing.md,
      paddingVertical: theme.spacing.md,
      gap: theme.spacing.sm,
      minHeight: 56,
      justifyContent: 'center',
    },
    rowHeader: {
      flexDirection: 'row',
      justifyContent: 'space-between',
      alignItems: 'center',
      gap: theme.spacing.md,
    },
    legend: {
      flexDirection: 'row',
      alignItems: 'center',
      gap: theme.spacing.sm,
      flex: 1,
    },
    legendDot: {
      width: 8,
      height: 8,
      borderRadius: 4,
    },
    rowTitle: {
      ...theme.typography.body,
      color: theme.colors.ink,
      flexShrink: 1,
    },
    rowValue: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      fontVariant: ['tabular-nums'],
    },
    latestBadge: {
      backgroundColor: theme.colors.signal,
      borderRadius: theme.radius.pill,
      paddingHorizontal: theme.spacing.sm,
      paddingVertical: 2,
    },
    latestBadgeText: {
      fontFamily: theme.fonts.semibold,
      fontSize: 11,
      lineHeight: 14,
      color: theme.colors.onSignal,
    },
    barTrack: {
      height: 4,
      borderRadius: 2,
      backgroundColor: theme.colors.line,
      overflow: 'hidden',
    },
    barFill: {
      height: '100%',
      borderRadius: 2,
    },
    warningWrap: {
      paddingHorizontal: theme.spacing.md,
      paddingBottom: theme.spacing.md,
    },
    warningCallout: {
      borderWidth: 1,
      borderColor: theme.colors.warn,
      borderRadius: theme.radius.tile,
      backgroundColor: `${theme.colors.warn}1F`,
      padding: theme.spacing.md,
    },
    warningCalloutText: {
      ...theme.typography.label,
      color: theme.colors.warn,
      lineHeight: 18,
    },
    toggleButton: {
      minHeight: 44,
      justifyContent: 'center',
      alignItems: 'center',
    },
    toggleText: {
      ...theme.typography.label,
      color: theme.colors.signalText,
    },
    chipWrap: {
      padding: theme.spacing.md,
      gap: theme.spacing.sm,
    },
    chipRow: {
      flexDirection: 'row',
      flexWrap: 'wrap',
      gap: theme.spacing.sm,
    },
    chip: {
      minHeight: 36,
      paddingHorizontal: theme.spacing.lg,
      paddingVertical: theme.spacing.sm,
      borderRadius: theme.radius.pill,
      backgroundColor: theme.colors.surface,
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
      padding: theme.spacing.md,
    },
  });

export default SoftwareScreen;