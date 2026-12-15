import React, { useEffect, useState } from 'react';
import { View, Text, StyleSheet, ScrollView, RefreshControl, ActivityIndicator, Image, TouchableOpacity } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import BigStatCard from '../components/BigStatCard';
import { colors, spacing, radius, typography } from '../theme';
import ProtocolDistribution from '../components/ProtocolDistribution';
import SoftwareClients from '../components/SoftwareClients';
import ChartCard from '../components/ChartCard';
import SoftwareHistoryChart from '../components/SoftwareHistoryChart';
import { fetchStats, fetchHistoricalStats, fetchIncomingStats, fetchSoftwareStats, fetchSoftwareHistory } from '../services/api';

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
  const [stats, setStats] = useState(null);
  const [changes, setChanges] = useState(null);
  const [softwareData, setSoftwareData] = useState([]);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState(null);
  const [lastUpdated, setLastUpdated] = useState(null);

  const loadStaticData = async () => {
    try {
      const [statsData, incomingData, softwareStats, history] = await Promise.all([
        fetchStats(),
        fetchIncomingStats(),
        fetchSoftwareStats(),
        fetchHistoricalStats('24h').catch(() => null)
      ]);
      setStats(statsData);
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
        <ActivityIndicator size="large" color={colors.accent} />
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
            <Text style={styles.subtitle}>Bitcoin Network Monitor</Text>
          </View>
        </View>
        <View style={styles.errorContainer}>
          <Text style={styles.errorText}>Could not load network data.</Text>
          <TouchableOpacity
            style={styles.retryButton}
            onPress={() => { setLoading(true); loadStaticData(); }}
            accessibilityRole="button"
            accessibilityLabel="Retry"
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
        refreshControl={<RefreshControl refreshing={refreshing} onRefresh={onRefresh} tintColor={colors.accent} />}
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
            title="Listening Nodes"
            value={stats?.incoming_nodes}
            change={changes?.listening}
            changeLabel="vs 24h ago"
            color={colors.accent}
          />
          <BigStatCard
            title="Total Nodes"
            value={stats?.total_nodes}
            change={changes?.total}
            changeLabel="vs 24h ago"
            color={colors.success}
          />
        </View>

        <View style={styles.rowCards}>
          <View style={[styles.smallCard, { flex: 1 }]}>
            <Text style={styles.smallCardTitle} numberOfLines={1} adjustsFontSizeToFit={true}>Archive Nodes</Text>
            <Text style={styles.smallCardValue} numberOfLines={1} adjustsFontSizeToFit={true}>{stats?.archive_nodes?.toLocaleString() || 0}</Text>
          </View>
          
          <View style={[styles.smallCard, { flex: 1, backgroundColor: colors.accent }]}>
            <Text style={[styles.smallCardTitle, { color: colors.accentText }]} numberOfLines={1} adjustsFontSizeToFit={true}>BIP110</Text>
            <Text style={[styles.smallCardValue, { color: colors.accentText }]} numberOfLines={1} adjustsFontSizeToFit={true}>{stats?.bip110_nodes?.toLocaleString() || 0}</Text>
          </View>
        </View>

        {/* Botón Check Node */}
        <TouchableOpacity
          style={styles.checkNodeButton}
          onPress={() => navigation.navigate('CheckNode')}
          accessibilityRole="button"
          accessibilityLabel="Check Node by Address"
        >
          <Text style={styles.checkNodeButtonText}>🔍 Check Node by Address</Text>
        </TouchableOpacity>

        {/* Botón Browse Nodes */}
        <TouchableOpacity
          style={styles.browseNodesButton}
          onPress={() => navigation.navigate('NodeList')}
          accessibilityRole="button"
          accessibilityLabel="Browse Nodes"
        >
          <Text style={styles.browseNodesButtonText}>📋 Browse Nodes</Text>
        </TouchableOpacity>

        <ProtocolDistribution data={protocolData} />

        <SoftwareClients data={softwareData} />

        <ChartCard
          title="Listening Nodes History"
          loadData={loadHistoryData}
          dataKey="incoming_nodes"
          color={colors.accent}
        />

        <ChartCard
          title="Total Nodes History"
          loadData={loadHistoryData}
          dataKey="total_nodes"
          color={colors.success}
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
    backgroundColor: colors.bg,
  },
  center: {
    flex: 1,
    justifyContent: 'center',
    alignItems: 'center',
    backgroundColor: colors.bg,
  },
  errorContainer: {
    flex: 1,
    justifyContent: 'center',
    alignItems: 'center',
    padding: spacing.xl,
  },
  errorText: {
    ...typography.body,
    color: colors.textSecondary,
    textAlign: 'center',
    marginBottom: spacing.xl,
  },
  retryButton: {
    backgroundColor: colors.accent,
    borderRadius: radius.lg,
    paddingVertical: spacing.md,
    paddingHorizontal: spacing.xxl,
  },
  retryButtonText: {
    ...typography.h3,
    color: colors.accentText,
  },
  header: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    padding: spacing.xl,
    gap: spacing.md,
  },
  logoImage: {
    width: 50,
    height: 50,
    borderRadius: radius.sm,
  },
  logo: {
    ...typography.h1,
    color: colors.accent,
    letterSpacing: 2,
  },
  subtitle: {
    fontSize: 14,
    color: colors.textMuted,
    marginTop: 2,
  },
  updatedText: {
    ...typography.caption,
    color: colors.textMuted,
    textAlign: 'center',
    marginBottom: spacing.xs,
  },
  warningText: {
    ...typography.caption,
    color: colors.accent,
    textAlign: 'center',
    marginBottom: spacing.sm,
  },
  statsRow: {
    flexDirection: 'row',
    paddingHorizontal: spacing.sm,
  },
  rowCards: {
    flexDirection: 'row',
    paddingHorizontal: spacing.sm,
    marginTop: spacing.sm,
  },
  smallCard: {
    backgroundColor: colors.surfaceAlt,
    borderRadius: radius.lg,
    padding: spacing.lg,
    margin: spacing.sm,
    alignItems: 'center',
  },
  smallCardTitle: {
    ...typography.caption,
    color: colors.textMuted,
    fontWeight: '600',
    textTransform: 'uppercase',
    marginBottom: spacing.xs,
  },
  smallCardValue: {
    color: colors.text,
    fontSize: 24,
    fontWeight: 'bold',
  },
  checkNodeButton: {
    backgroundColor: colors.accent,
    borderRadius: radius.lg,
    padding: spacing.lg,
    marginHorizontal: spacing.lg,
    marginVertical: spacing.sm,
    alignItems: 'center',
  },
  checkNodeButtonText: {
    ...typography.h3,
    color: colors.accentText,
  },
  browseNodesButton: {
    backgroundColor: 'transparent',
    borderWidth: 1,
    borderColor: colors.accent,
    borderRadius: radius.lg,
    padding: spacing.lg,
    marginHorizontal: spacing.lg,
    marginVertical: spacing.sm,
    alignItems: 'center',
  },
  browseNodesButtonText: {
    ...typography.h3,
    color: colors.accent,
  },
});

export default DashboardScreen;
