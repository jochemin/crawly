import React, { useEffect, useState } from 'react';
import { View, Text, StyleSheet, ScrollView, RefreshControl, ActivityIndicator, Image, TouchableOpacity } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import BigStatCard from '../components/BigStatCard';
import ProtocolDistribution from '../components/ProtocolDistribution';
import SoftwareClients from '../components/SoftwareClients';
import ChartCard from '../components/ChartCard';
import SoftwareHistoryChart from '../components/SoftwareHistoryChart';
import { fetchStats, fetchHistoricalStats, fetchIncomingStats, fetchSoftwareStats } from '../services/api';

const DashboardScreen = ({ navigation }) => {
  const [stats, setStats] = useState(null);
  const [softwareData, setSoftwareData] = useState([]);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);

  const loadStaticData = async () => {
    try {
      const [statsData, incomingData, softwareStats] = await Promise.all([
        fetchStats(),
        fetchIncomingStats(),
        fetchSoftwareStats()
      ]);
      setStats(statsData);
      setSoftwareData(softwareStats);
    } catch (error) {
      console.error(error);
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
  };

  useEffect(() => {
    loadStaticData();
  }, []);

  const onRefresh = () => {
    setRefreshing(true);
    loadStaticData();
  };

  // Función para cargar datos históricos según el rango
  const loadHistoryData = async (range) => {
    return await fetchHistoricalStats(range);
  };

  // Función mock para software history (hasta tener el endpoint real)
  const loadSoftwareHistory = async (range) => {
    // Por ahora devolvemos datos simulados basados en softwareData
    const historyData = await fetchHistoricalStats(range);
    
    // Generar datos simulados para cada software top
    const topSoftware = softwareData.slice(0, 10);
    const timestamps = historyData.map(h => h.snapshot_time);
    
    const software = topSoftware.map((sw, index) => ({
      name: sw.soft || 'Unknown',
      counts: historyData.map(() => Math.floor(Math.random() * sw.node_count * 0.5) + Math.floor(sw.node_count * 0.5))
    }));
    
    return { timestamps, software };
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
    i2p: stats?.i2p_nodes || 0,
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

        {/* Botón Check Node */}
        <TouchableOpacity 
          style={styles.checkNodeButton}
          onPress={() => navigation.navigate('CheckNode')}
        >
          <Text style={styles.checkNodeButtonText}>🔍 Check Node by Address</Text>
        </TouchableOpacity>

        <ProtocolDistribution data={protocolData} />

        <SoftwareClients data={softwareData} />

        <ChartCard
          title="Listening Nodes History"
          loadData={loadHistoryData}
          dataKey="incoming_nodes"
          color="#F7931A"
        />

        <ChartCard
          title="Total Nodes History"
          loadData={loadHistoryData}
          dataKey="total_nodes"
          color="#4CAF50"
        />

        <SoftwareHistoryChart
          loadData={loadSoftwareHistory}
        />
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
  checkNodeButton: {
    backgroundColor: '#F7931A',
    borderRadius: 16,
    padding: 16,
    marginHorizontal: 16,
    marginVertical: 8,
    alignItems: 'center',
  },
  checkNodeButtonText: {
    color: '#1A1A2E',
    fontSize: 16,
    fontWeight: 'bold',
  },
});

export default DashboardScreen;
