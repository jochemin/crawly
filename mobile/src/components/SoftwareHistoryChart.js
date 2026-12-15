import React, { useState, useEffect, useMemo } from 'react';
import { View, Text, StyleSheet, ScrollView, ActivityIndicator, TouchableOpacity } from 'react-native';
import LineChart from './LineChart';
import TimeFilter from './TimeFilter';
import { useTheme } from '../theme';

const CHART_HEIGHT = 180;

const SoftwareHistoryChart = ({ loadData }) => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);
  const [timeRange, setTimeRange] = useState('24h');
  const [data, setData] = useState(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  // Series colours come from the theme palette
  const softwareColors = theme.colors.chart;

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
        color: softwareColors[index % softwareColors.length],
        values: (sw.counts || []).map((c) => Number(c) || 0),
      }))
    : [];
  const timestamps = hasData ? data.timestamps : [];

  return (
    <View style={styles.chartCard}>
      <Text style={styles.chartTitle}>Node software history</Text>
      <TimeFilter value={timeRange} onChange={handleTimeChange} />

      {loading ? (
        <View style={styles.stateContainer}>
          <ActivityIndicator size="small" color={theme.colors.signal} />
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
                  <View style={[styles.legendColor, { backgroundColor: softwareColors[index % softwareColors.length] }]} />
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

const makeStyles = (theme) =>
  StyleSheet.create({
    chartCard: {
      backgroundColor: theme.colors.surface,
      borderRadius: theme.radius.panel,
      borderWidth: 1,
      borderColor: theme.colors.line,
      padding: theme.spacing.lg,
      marginVertical: theme.spacing.sm,
    },
    chartTitle: {
      ...theme.typography.section,
      color: theme.colors.ink,
      marginBottom: theme.spacing.xs,
    },
    stateContainer: {
      height: CHART_HEIGHT,
      alignItems: 'center',
      justifyContent: 'center',
      padding: theme.spacing.md,
    },
    noData: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      textAlign: 'center',
    },
    errorText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      textAlign: 'center',
      marginBottom: theme.spacing.md,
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
    legendContainer: {
      marginTop: theme.spacing.sm,
      maxHeight: 80,
    },
    legend: {
      flexDirection: 'row',
      gap: theme.spacing.sm,
      paddingRight: theme.spacing.sm,
    },
    legendItem: {
      flexDirection: 'row',
      alignItems: 'center',
      backgroundColor: theme.colors.paper,
      borderWidth: 1,
      borderColor: theme.colors.line,
      borderRadius: theme.radius.pill,
      paddingHorizontal: theme.spacing.sm,
      paddingVertical: theme.spacing.xs,
    },
    legendColor: {
      width: 8,
      height: 8,
      borderRadius: 4,
      marginRight: theme.spacing.xs,
    },
    legendText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      maxWidth: 120,
    },
  });

export default SoftwareHistoryChart;