import React, { useState, useEffect, useMemo } from 'react';
import { View, Text, StyleSheet, ActivityIndicator, TouchableOpacity } from 'react-native';
import LineChart from './LineChart';
import TimeFilter from './TimeFilter';
import { useTheme } from '../theme';

const CHART_HEIGHT = 180;

const ChartCard = ({ title, loadData, dataKey, color }) => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);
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
          <ActivityIndicator size="small" color={theme.colors.signal} />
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
  });

export default ChartCard;