import React, { useState, useEffect } from 'react';
import { View, Text, StyleSheet, Dimensions } from 'react-native';
import { LineChart } from 'react-native-chart-kit';
import TimeFilter from './TimeFilter';
import { colors, spacing, radius, typography } from '../theme';

const screenWidth = Dimensions.get('window').width;

const ChartCard = ({ title, loadData, dataKey, color = colors.accent }) => {
  const [timeRange, setTimeRange] = useState('24h');
  const [data, setData] = useState([]);
  const [loading, setLoading] = useState(true);

  const loadChartData = async (range) => {
    setLoading(true);
    try {
      const result = await loadData(range);
      setData(result);
    } catch (error) {
      console.error('Error loading chart data:', error);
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

  const getChartData = () => {
    if (!data || data.length === 0) return null;

    const slicedData = data.slice(-7);
    return {
      labels: slicedData.map((h) => {
        const date = new Date(h.snapshot_time);
        return `${date.getDate()}/${date.getMonth() + 1}`;
      }),
      datasets: [{
        data: slicedData.map(h => h[dataKey] || 0),
        color: () => color,
        strokeWidth: 2
      }]
    };
  };

  const chartData = getChartData();

  return (
    <View style={styles.chartCard}>
      <Text style={styles.chartTitle}>{title}</Text>
      <TimeFilter value={timeRange} onChange={handleTimeChange} />
      {chartData ? (
        <LineChart
          data={chartData}
          width={screenWidth - 64}
          height={160}
          chartConfig={{
            backgroundColor: colors.surface,
            backgroundGradientFrom: colors.surface,
            backgroundGradientTo: colors.surface,
            decimalPlaces: 0,
            color: () => color,
            labelColor: () => colors.textMuted,
            style: { borderRadius: radius.lg },
            propsForDots: { r: 3, strokeWidth: 2, stroke: color }
          }}
          bezier
          withDots={false}
          withShadow={false}
          withInnerLines={false}
          style={{ borderRadius: radius.lg, marginVertical: spacing.sm }}
        />
      ) : (
        <Text style={styles.noData}>No historical data</Text>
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
  noData: {
    ...typography.body,
    color: colors.textMuted,
    textAlign: 'center',
    padding: spacing.xl,
  },
});

export default ChartCard;
