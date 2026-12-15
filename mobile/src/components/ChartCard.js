import React, { useState, useEffect } from 'react';
import { View, Text, StyleSheet, ActivityIndicator, TouchableOpacity } from 'react-native';
import LineChart from './LineChart';
import TimeFilter from './TimeFilter';
import { colors, spacing, radius, typography } from '../theme';

const CHART_HEIGHT = 180;

const ChartCard = ({ title, loadData, dataKey, color = colors.accent }) => {
  const [timeRange, setTimeRange] = useState('24h');
  const [data, setData] = useState([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  const loadChartData = async (range) => {
    setLoading(true);
    setError(null);
    try {
      const result = await loadData(range);
      setData(Array.isArray(result) ? result : []);
    } catch (err) {
      console.error('Error loading chart data:', err);
      setError(err);
      setData([]);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadChartData(timeRange);
  }, [timeRange]);

  const handleTimeChange = (newRange) => {
    setTimeRange(newRange);
  };

  const hasData = data.length > 0;
  const series = hasData
    ? [{ name: title, color, values: data.map((h) => Number(h[dataKey]) || 0) }]
    : [];
  const timestamps = hasData ? data.map((h) => h.snapshot_time) : [];

  return (
    <View style={styles.chartCard}>
      <Text style={styles.chartTitle}>{title}</Text>
      <TimeFilter value={timeRange} onChange={handleTimeChange} />
      {loading ? (
        <View style={styles.stateContainer}>
          <ActivityIndicator size="small" color={colors.accent} />
        </View>
      ) : error ? (
        <View style={styles.stateContainer}>
          <Text style={styles.errorText}>Could not load chart data.</Text>
          <TouchableOpacity
            style={styles.retryButton}
            onPress={() => loadChartData(timeRange)}
            accessibilityRole="button"
            accessibilityLabel={`Retry loading ${title}`}
          >
            <Text style={styles.retryButtonText}>Retry</Text>
          </TouchableOpacity>
        </View>
      ) : !hasData ? (
        <View style={styles.stateContainer}>
          <Text style={styles.noData}>No data for this period</Text>
        </View>
      ) : (
        <LineChart
          series={series}
          timestamps={timestamps}
          height={CHART_HEIGHT}
          range={timeRange}
        />
      )}
    </View>
  );
};

const styles = StyleSheet.create({
  chartCard: {
    backgroundColor: colors.surface,
    borderRadius: radius.lg,
    borderWidth: 1,
    borderColor: colors.border,
    padding: spacing.lg,
    marginHorizontal: spacing.lg,
    marginVertical: spacing.sm,
    elevation: 4,
  },
  chartTitle: {
    ...typography.h3,
    color: colors.text,
    marginBottom: spacing.sm,
  },
  stateContainer: {
    height: CHART_HEIGHT,
    alignItems: 'center',
    justifyContent: 'center',
    padding: spacing.md,
  },
  noData: {
    ...typography.body,
    color: colors.textMuted,
    textAlign: 'center',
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
    paddingVertical: spacing.sm,
    paddingHorizontal: spacing.xl,
    minHeight: 44,
    justifyContent: 'center',
  },
  retryButtonText: {
    ...typography.h3,
    color: colors.accentText,
  },
});

export default ChartCard;