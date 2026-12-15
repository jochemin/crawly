import React, { useEffect, useState, useMemo } from 'react';
import { View, Text, StyleSheet, ScrollView, RefreshControl, ActivityIndicator, Image, TouchableOpacity } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import BigStatCard from '../components/BigStatCard';
import { useTheme } from '../theme';
import ProtocolDistribution from '../components/ProtocolDistribution';
import NetworkHealthCard from '../components/NetworkHealthCard';
import SoftwareClients from '../components/SoftwareClients';
import ChartCard from '../components/ChartCard';
import SoftwareHistoryChart from '../components/SoftwareHistoryChart';
import { fetchStats, fetchHistoricalStats, fetchIncomingStats, fetchSoftwareStats, fetchSoftwareHistory, fetchNetworkHealth } from '../services/api';

// change = valor actual - valor del punto más antiguo del histórico de 24h
const buildChanges = (statsData, history) => {
  if (!Array.isArray(history) || history.length === 0) return null;
  const oldest = history.reduce((acc, point) =>
    new Date(point.snapshot_time) < new Date(acc.snapshot_time) ? point : acc
  );
  const diff = (current, past) => (current != null && past != null ? current - past : undefined);
  return {
    listening: diff(statsData?.incoming_nodes, oldest.incoming_nodes),
    total: diff(statsData?.total_nodes, oldest.total_nodes)
  };
};

const DashboardScreen = ({ navigation }) => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);
  const [stats, setStats] = useState(null);
  const [health, setHealth] = useState(null);
  const [changes, setChanges] = useState(null);
  const [softwareData, setSoftwareData] = useState([]);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState(null);
  const [lastUpdated, setLastUpdated] = useState(null);

  const loadStaticData = async () => {
    try {
      const [statsData, incomingData, softwareStats, history, healthData] = await Promise.all([
        fetchStats(),
        fetchIncomingStats(),
        fetchSoftwareStats(),
        fetchHistoricalStats('24h').catch(() => null),
        fetchNetworkHealth().catch(() => null)
      ]);
      setStats(statsData);
      setHealth(healthData);
      setSoftwareData(softwareStats);
      setChanges(buildChanges(statsData, history));
      setError(null);
      setLastUpdated(new Date());
    } catch (err) {
      console.error(err);
      setError(err);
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

  // Función para cargar historial de software con datos reales
  const loadSoftwareHistory = async (range) => {
    return await fetchSoftwareHistory(range);
  };

  if (loading) {
    return (
      <View style={styles.center}>
        <ActivityIndicator size="large" color={theme.colors.signal} />
      </View>
    );
  }

  if (error && !stats) {
    return (
      <SafeAreaView style={styles.container}>
        <View style={styles.header}>
          <Image
            source={require('../../assets/crawly_transparent.png')}
            style={styles.logoImage}
          />
          <View>
            <Text style={styles.logo}>Crawly</Text>
            <Text style={styles.subtitle}>Bitcoin network monitor</Text>
          </View>
        </View>
        <View style={styles.errorContainer}>
          <Text style={styles.errorText}>Couldn't load network data.</Text>
          <TouchableOpacity
            style={styles.retryButton}
            onPress={() => { setLoading(true); loadStaticData(); }}
            accessibilityRole="button"
            accessibilityLabel="Retry loading network data"
          >
            <Text style={styles.retryButtonText}>Retry</Text>
          </TouchableOpacity>
        </View>
      </SafeAreaView>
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
        contentContainerStyle={styles.content}
        refreshControl={<RefreshControl refreshing={refreshing} onRefresh={onRefresh} tintColor={theme.colors.signal} />}
      >
        <View style={styles.header}>
          <Image
            source={require('../../assets/crawly_transparent.png')}
            style={styles.logoImage}
          />
          <View>
            <Text style={styles.logo}>Crawly</Text>
            <Text style={styles.subtitle}>Bitcoin network monitor</Text>
          </View>
        </View>

        {lastUpdated && (
          <Text style={styles.updatedText}>
            Updated {lastUpdated.toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' })}
          </Text>
        )}

        {error && stats && (
          <Text style={styles.warningText}>Showing cached data – refresh failed</Text>
        )}

        <View style={styles.statsRow}>
          <BigStatCard
            title="Listening nodes"
            value={stats?.incoming_nodes}
            change={changes?.listening}
            changeLabel="vs 24h ago"
          />
          <BigStatCard
            title="Total nodes"
            value={stats?.total_nodes}
            change={changes?.total}
            changeLabel="vs 24h ago"
          />
        </View>

        <View style={styles.archiveRow}>
          <View style={styles.archiveColumn}>
            <Text style={styles.archiveTitle}>Archive nodes</Text>
            <Text style={styles.archiveValue} maxFontSizeMultiplier={1.4}>{stats?.archive_nodes?.toLocaleString() || 0}</Text>
          </View>
        </View>

        {/* Botón Check Node */}
        <TouchableOpacity
          style={styles.checkNodeButton}
          onPress={() => navigation.navigate('CheckNode')}
          accessibilityRole="button"
          accessibilityLabel="Check node by address"
        >
          <Text style={styles.checkNodeButtonText}>Check node by address</Text>
        </TouchableOpacity>

        <ProtocolDistribution data={protocolData} />

        <NetworkHealthCard data={health} />

        <SoftwareClients data={softwareData} />

        <ChartCard
          title="Listening nodes history"
          loadData={loadHistoryData}
          dataKey="incoming_nodes"
          color={theme.colors.chart[0]}
        />

        <ChartCard
          title="Total nodes history"
          loadData={loadHistoryData}
          dataKey="total_nodes"
          color={theme.colors.chart[1]}
        />

        <SoftwareHistoryChart
          loadData={loadSoftwareHistory}
        />
      </ScrollView>
    </SafeAreaView>
  );
};

const makeStyles = (theme) =>
  StyleSheet.create({
    container: {
      flex: 1,
      backgroundColor: theme.colors.paper,
    },
    content: {
      paddingHorizontal: theme.spacing.lg,
      paddingBottom: theme.spacing.xl,
    },
    center: {
      flex: 1,
      justifyContent: 'center',
      alignItems: 'center',
      backgroundColor: theme.colors.paper,
    },
    errorContainer: {
      flex: 1,
      justifyContent: 'center',
      alignItems: 'center',
      padding: theme.spacing.xl,
    },
    errorText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      textAlign: 'center',
      marginBottom: theme.spacing.lg,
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
    header: {
      flexDirection: 'row',
      alignItems: 'center',
      justifyContent: 'center',
      paddingTop: theme.spacing.xl,
      paddingBottom: theme.spacing.md,
      gap: theme.spacing.md,
    },
    logoImage: {
      width: 50,
      height: 50,
      borderRadius: theme.radius.tile,
    },
    logo: {
      fontFamily: theme.fonts.hero,
      fontSize: 28,
      lineHeight: 32,
      color: theme.colors.ink,
    },
    subtitle: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginTop: 2,
    },
    updatedText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      textAlign: 'center',
      marginBottom: theme.spacing.xs,
    },
    warningText: {
      ...theme.typography.label,
      color: theme.colors.warn,
      textAlign: 'center',
      marginBottom: theme.spacing.sm,
    },
    statsRow: {
      flexDirection: 'row',
      gap: theme.spacing.lg,
      marginTop: theme.spacing.md,
    },
    archiveRow: {
      flexDirection: 'row',
      marginTop: theme.spacing.lg,
    },
    archiveColumn: {
      flex: 1,
      alignItems: 'center',
    },
    archiveTitle: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginBottom: theme.spacing.xs,
    },
    archiveValue: {
      ...theme.typography.stat,
      color: theme.colors.ink,
    },
    checkNodeButton: {
      backgroundColor: theme.colors.signal,
      borderRadius: theme.radius.pill,
      paddingVertical: theme.spacing.md,
      marginVertical: theme.spacing.lg,
      alignItems: 'center',
      minHeight: 48,
      justifyContent: 'center',
    },
    checkNodeButtonText: {
      fontFamily: theme.fonts.semibold,
      fontSize: 15,
      lineHeight: 20,
      color: theme.colors.onSignal,
    },
  });

export default DashboardScreen;