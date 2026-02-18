import React, { useState, useEffect } from 'react';
import { View, Text, StyleSheet, Dimensions, ScrollView } from 'react-native';
import { LineChart } from 'react-native-chart-kit';
import TimeFilter from './TimeFilter';

const screenWidth = Dimensions.get('window').width;

// Colores para las diferentes líneas de software
const SOFTWARE_COLORS = [
  '#F7931A', // Bitcoin orange
  '#4CAF50', // Green
  '#2196F3', // Blue
  '#9C27B0', // Purple
  '#FF5722', // Orange
  '#00BCD4', // Cyan
  '#E91E63', // Pink
  '#8BC34A', // Light green
  '#FFEB3B', // Yellow
  '#795548', // Brown
];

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
              backgroundColor: '#1F4068',
              backgroundGradientFrom: '#1F4068',
              backgroundGradientTo: '#1F4068',
              decimalPlaces: 0,
              color: (opacity = 1) => `rgba(255, 255, 255, ${opacity})`,
              labelColor: () => '#888',
              style: { borderRadius: 16 },
              propsForDots: { r: 2, strokeWidth: 1 },
            }}
            bezier
            withDots={false}
            withShadow={false}
            withInnerLines={false}
            style={{ borderRadius: 16, marginVertical: 8 }}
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
    backgroundColor: '#1F4068',
    borderRadius: 16,
    padding: 16,
    marginHorizontal: 16,
    marginVertical: 8,
    elevation: 4,
  },
  chartTitle: {
    color: '#FFF',
    fontSize: 16,
    fontWeight: 'bold',
    marginBottom: 8,
  },
  noData: {
    color: '#888',
    textAlign: 'center',
    padding: 20,
  },
  legendContainer: {
    marginTop: 8,
    maxHeight: 80,
  },
  legend: {
    flexDirection: 'row',
    flexWrap: 'wrap',
    gap: 8,
  },
  legendItem: {
    flexDirection: 'row',
    alignItems: 'center',
    backgroundColor: 'rgba(0,0,0,0.2)',
    borderRadius: 8,
    paddingHorizontal: 8,
    paddingVertical: 4,
    marginRight: 8,
    marginBottom: 4,
  },
  legendColor: {
    width: 12,
    height: 12,
    borderRadius: 6,
    marginRight: 6,
  },
  legendText: {
    color: '#FFF',
    fontSize: 11,
    maxWidth: 120,
  },
});

export default SoftwareHistoryChart;
