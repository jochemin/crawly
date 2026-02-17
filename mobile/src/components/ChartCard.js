import React, { useState, useEffect } from 'react';
import { View, Text, StyleSheet, Dimensions } from 'react-native';
import { LineChart } from 'react-native-chart-kit';
import TimeFilter from './TimeFilter';

const screenWidth = Dimensions.get('window').width;

const ChartCard = ({ title, loadData, dataKey, color = '#F7931A' }) => {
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
            backgroundColor: '#1F4068',
            backgroundGradientFrom: '#1F4068',
            backgroundGradientTo: '#1F4068',
            decimalPlaces: 0,
            color: () => color,
            labelColor: () => '#888',
            style: { borderRadius: 16 },
            propsForDots: { r: 3, strokeWidth: 2, stroke: color }
          }}
          bezier
          withDots={false}
          withShadow={false}
          withInnerLines={false}
          style={{ borderRadius: 16, marginVertical: 8 }}
        />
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
});

export default ChartCard;
