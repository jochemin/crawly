import React, { useState, useEffect } from 'react';
import { View, Text, StyleSheet, Dimensions, ScrollView } from 'react-native';
import { LineChart } from 'react-native-chart-kit';
import TimeFilter from './TimeFilter';
import { colors, spacing, radius, typography } from '../theme';

const screenWidth = Dimensions.get('window').width;

// Colores para las diferentes líneas de software
const SOFTWARE_COLORS = colors.chart;

const SoftwareHistoryChart = ({ loadData }) => {
  const [timeRange, setTimeRange] = useState('24h');
  const [data, setData] = useState(null);
  const [loading, setLoading] = useState(true);

  const loadChartData = async (range) => {
    setLoading(true);
    try {
      const result = await loadData(range);
      setData(result);
    } catch (error) {
      console.error('Error loading software history:', error);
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
    if (!data || !data.timestamps || data.timestamps.length === 0) return null;

    const labels = data.timestamps.slice(-7).map((ts) => {
      const date = new Date(ts);
      return `${date.getDate()}/${date.getMonth() + 1}`;
    });

    const datasets = data.software.map((sw, index) => ({
      data: sw.counts.slice(-7),
      color: () => SOFTWARE_COLORS[index % SOFTWARE_COLORS.length],
      strokeWidth: 2
    }));

    return { labels, datasets };
  };

  const chartData = getChartData();

  return (
    <View style={styles.chartCard}>
      <Text style={styles.chartTitle}>Node Software History</Text>
      <TimeFilter value={timeRange} onChange={handleTimeChange} />
      
      {chartData ? (
        <>
          <LineChart
            data={chartData}
            width={screenWidth - 64}
            height={180}
            chartConfig={{
              backgroundColor: colors.surface,
              backgroundGradientFrom: colors.surface,
              backgroundGradientTo: colors.surface,
              decimalPlaces: 0,
              color: (opacity = 1) => `rgba(255, 255, 255, ${opacity})`,
              labelColor: () => colors.textMuted,
              style: { borderRadius: radius.lg },
              propsForDots: { r: 2, strokeWidth: 1 },
            }}
            bezier
            withDots={false}
            withShadow={false}
            withInnerLines={false}
            style={{ borderRadius: radius.lg, marginVertical: spacing.sm }}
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
