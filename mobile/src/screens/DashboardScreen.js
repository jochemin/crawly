import React, { useEffect, useState } from 'react';
import { View, Text, StyleSheet, ScrollView, RefreshControl, ActivityIndicator, Dimensions, Image } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { LineChart } from 'react-native-chart-kit';
import BigStatCard from '../components/BigStatCard';
import TimeFilter from '../components/TimeFilter';
import ProtocolDistribution from '../components/ProtocolDistribution';
import SoftwareClients from '../components/SoftwareClients';
import { fetchStats, fetchHistoricalStats, fetchIncomingStats, fetchSoftwareStats } from '../services/api';

const screenWidth = Dimensions.get('window').width;

const DashboardScreen = ({ navigation }) => {
  const [stats, setStats] = useState(null);
  const [history, setHistory] = useState([]);
  const [softwareData, setSoftwareData] = useState([]);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [timeRange, setTimeRange] = useState('24h');

  const loadData = async (range = '24h') => {
    try {
      const [statsData, historyData, incomingData, softwareStats] = await Promise.all([
        fetchStats(),
        fetchHistoricalStats(range),
        fetchIncomingStats(),
        fetchSoftwareStats()
      ]);
      setStats(statsData);
      setHistory(historyData);
      setSoftwareData(softwareStats);
    } catch (error) {
      console.error(error);
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
  };

  useEffect(() => {
    loadData(timeRange);
  }, [timeRange]);

  const onRefresh = () => {
    setRefreshing(true);
    loadData(timeRange);
  };

  if (loading) {
    return (
      <View style={styles.center}>
        <ActivityIndicator size="large" color="#F7931A" />
      </View>
    );
  }

  const protocolData = {
    ipv4: stats?.ipv4_nodes || 0,
    ipv6: stats?.ipv6_nodes || 0,
    tor: stats?.tor_nodes || 0,
    i2p: stats?.i2p_nodes || 0, // TODO: Backend needs to add i2p_nodes to /api/stats
  };

  const chartData = {
    labels: history.slice(-7).map((h, i) => {
      const date = new Date(h.snapshot_time);
      return `${date.getDate()}/${date.getMonth() + 1}`;
    }),
    datasets: [{
      data: history.slice(-7).map(h => h.incoming_nodes || 0),
      color: () => '#F7931A',
      strokeWidth: 2
    }]
  };

  return (
    <SafeAreaView style={styles.container}>
      <ScrollView
        refreshControl={<RefreshControl refreshing={refreshing} onRefresh={onRefresh} tintColor="#F7931A" />}
      >
        <View style={styles.header}>
          <Image
            source={require('../../assets/crawly_transparent.png')}
            style={styles.logoImage}
          />
          <View>
            <Text style={styles.logo}>Crawly</Text>
            <Text style={styles.subtitle}>Bitcoin Network Monitor</Text>
          </View>
        </View>

        <TimeFilter value={timeRange} onChange={setTimeRange} />

        <View style={styles.statsRow}>
          <BigStatCard
            title="Listening Nodes"
            value={stats?.incoming_nodes}
            change={234}
            changeLabel="vs last period"
            color="#F7931A"
          />
          <BigStatCard
            title="Total Nodes"
            value={stats?.total_nodes}
            change={1024}
            changeLabel="vs last period"
            color="#4CAF50"
          />
        </View>

        <View style={styles.rowCards}>
          <View style={[styles.smallCard, { flex: 1 }]}>
            <Text style={styles.smallCardTitle} numberOfLines={1} adjustsFontSizeToFit={true}>Archive Nodes</Text>
            <Text style={styles.smallCardValue} numberOfLines={1} adjustsFontSizeToFit={true}>{stats?.archive_nodes?.toLocaleString() || 0}</Text>
          </View>
          
          <View style={[styles.smallCard, { flex: 1, backgroundColor: '#F7931A' }]}>
            <Text style={[styles.smallCardTitle, { color: '#1A1A2E' }]} numberOfLines={1} adjustsFontSizeToFit={true}>BIP110</Text>
            <Text style={[styles.smallCardValue, { color: '#1A1A2E' }]} numberOfLines={1} adjustsFontSizeToFit={true}>{stats?.bip110_nodes?.toLocaleString() || 0}</Text>
          </View>
        </View>

        <ProtocolDistribution data={protocolData} />

        <SoftwareClients data={softwareData} />

        <View style={styles.chartCard}>
          <Text style={styles.chartTitle}>Listening Nodes History</Text>
          {history.length > 0 ? (
            <LineChart
              data={chartData}
              width={screenWidth - 64}
              height={180}
              chartConfig={{
                backgroundColor: '#1F4068',
                backgroundGradientFrom: '#1F4068',
                backgroundGradientTo: '#1F4068',
                decimalPlaces: 0,
                color: () => '#F7931A',
                labelColor: () => '#888',
                style: { borderRadius: 16 },
                propsForDots: { r: 4, strokeWidth: 2, stroke: '#F7931A' }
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
      </ScrollView>
    </SafeAreaView>
  );
};

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: '#1A1A2E',
  },
  center: {
    flex: 1,
    justifyContent: 'center',
    alignItems: 'center',
    backgroundColor: '#1A1A2E',
  },
  header: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    padding: 20,
    gap: 12,
  },
  logoImage: {
    width: 50,
    height: 50,
    borderRadius: 8,
  },
  logo: {
    fontSize: 28,
    fontWeight: 'bold',
    color: '#F7931A',
    letterSpacing: 2,
  },
  subtitle: {
    fontSize: 14,
    color: '#888',
    marginTop: 2,
  },
  statsRow: {
    flexDirection: 'row',
    paddingHorizontal: 8,
  },
  rowCards: {
    flexDirection: 'row',
    paddingHorizontal: 8,
    marginTop: 8,
  },
  smallCard: {
    backgroundColor: '#1F4068',
    borderRadius: 16,
    padding: 16,
    margin: 8,
    alignItems: 'center',
  },
  smallCardTitle: {
    color: '#888',
    fontSize: 12,
    fontWeight: '600',
    textTransform: 'uppercase',
    marginBottom: 4,
  },
  smallCardValue: {
    color: '#FFF',
    fontSize: 24,
    fontWeight: 'bold',
  },
  chartCard: {
    backgroundColor: '#1F4068',
    borderRadius: 16,
    padding: 20,
    margin: 16,
    elevation: 4,
  },
  chartTitle: {
    color: '#FFF',
    fontSize: 18,
    fontWeight: 'bold',
    marginBottom: 12,
  },
  noData: {
    color: '#888',
    textAlign: 'center',
    padding: 20,
  },
});

export default DashboardScreen;
