import React, { useState, useEffect } from 'react';
import { View, Text, StyleSheet, ScrollView, ActivityIndicator, TouchableOpacity } from 'react-native';
import LineChart from './LineChart';
import TimeFilter from './TimeFilter';
import { colors, spacing, radius, typography } from '../theme';

const CHART_HEIGHT = 180;

// Colores para las diferentes líneas de software
const SOFTWARE_COLORS = colors.chart;

const SoftwareHistoryChart = ({ loadData }) => {
  const [timeRange, setTimeRange] = useState('24h');
  const [data, setData] = useState(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  const loadChartData = async (range) => {
    setLoading(true);
    setError(null);
    try {
      const result = await loadData(range);
      setData(result);
    } catch (err) {
      console.error('Error loading software history:', err);
      setError(err);
      setData(null);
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

  const hasData = Boolean(
    data &&
    Array.isArray(data.timestamps) && data.timestamps.length > 0 &&
    Array.isArray(data.software) && data.software.length > 0
  );

  const series = hasData
    ? data.software.map((sw, index) => ({
        name: sw.name,
        color: SOFTWARE_COLORS[index % SOFTWARE_COLORS.length],
        values: (sw.counts || []).map((c) => Number(c) || 0),
      }))
    : [];
  const timestamps = hasData ? data.timestamps : [];

  return (
    <View style={styles.chartCard}>
      <Text style={styles.chartTitle}>Node Software History</Text>
      <TimeFilter value={timeRange} onChange={handleTimeChange} />

      {loading ? (
        <View style={styles.stateContainer}>
          <ActivityIndicator size="small" color={colors.accent} />
        </View>
      ) : error ? (
        <View style={styles.stateContainer}>
          <Text style={styles.errorText}>Could not load software history.</Text>
          <TouchableOpacity
            style={styles.retryButton}
            onPress={() => loadChartData(timeRange)}
            accessibilityRole="button"
            accessibilityLabel="Retry loading node software history"
          >
            <Text style={styles.retryButtonText}>Retry</Text>
          </TouchableOpacity>
        </View>
      ) : !hasData ? (
        <View style={styles.stateContainer}>
          <Text style={styles.noData}>No data for this period</Text>
        </View>
      ) : (
        <>
          <LineChart
            series={series}
            timestamps={timestamps}
            height={CHART_HEIGHT}
            range={timeRange}
          />

          {/* Leyenda */}
          <ScrollView horizontal showsHorizontalScrollIndicator={false} style={styles.legendContainer}>
            <View style={styles.legend}>
              {data.software.map((sw, index) => (
                <View key={sw.name} style={styles.legendItem}>
                  <View style={[styles.legendColor, { backgroundColor: SOFTWARE_COLORS[index % SOFTWARE_COLORS.length] }]} />
                  <Text style={styles.legendText} numberOfLines={1}>{sw.name}</Text>
                </View>
              ))}
            </View>
          </ScrollView>
        </>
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
  legendContainer: {
    marginTop: spacing.sm,
    maxHeight: 80,
  },
  legend: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: spacing.sm,
  },
  legendItem: {
    flexDirection: 'row',
    alignItems: 'center',
    backgroundColor: colors.surfaceAlt,
    borderRadius: radius.sm,
    paddingHorizontal: spacing.sm,
    paddingVertical: spacing.xs,
    marginRight: spacing.sm,
    marginBottom: spacing.xs,
  },
  legendColor: {
    width: 12,
    height: 12,
    borderRadius: 6,
    marginRight: 6,
  },
  legendText: {
    color: colors.text,
    fontSize: 11,
    maxWidth: 120,
  },
});

export default SoftwareHistoryChart;