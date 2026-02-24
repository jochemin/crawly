import React, { useEffect, useState } from 'react';
import { 
  View, 
  Text, 
  StyleSheet, 
  ScrollView, 
  RefreshControl, 
  ActivityIndicator, 
  TouchableOpacity,
  Dimensions
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { LinearGradient } from 'expo-linear-gradient';
import { BlurView } from 'expo-blur';
import BigStatCard from '../components/BigStatCard';
import ProtocolDistribution from '../components/ProtocolDistribution';
import SoftwareClients from '../components/SoftwareClients';
import ChartCard from '../components/ChartCard';
import SoftwareHistoryChart from '../components/SoftwareHistoryChart';
import { fetchStats, fetchHistoricalStats, fetchIncomingStats, fetchSoftwareStats, fetchSoftwareHistory } from '../services/api';

const { width: SCREEN_WIDTH } = Dimensions.get('window');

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

  const loadHistoryData = async (range) => {
    return await fetchHistoricalStats(range);
  };

  const loadSoftwareHistory = async (range) => {
    return await fetchSoftwareHistory(range);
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
      {/* Background gradient for depth */}
      <LinearGradient
        colors={['#0D0D12', '#1A1A24', '#0D0D12']}
        style={styles.backgroundGradient}
      />
      
      <ScrollView
        refreshControl={
          <RefreshControl 
            refreshing={refreshing} 
            onRefresh={onRefresh} 
            tintColor="#F7931A"
            colors={['#F7931A']}
          />
        }
        contentContainerStyle={styles.scrollContent}
        showsVerticalScrollIndicator={false}
      >
        {/* Asymmetric Header - Left aligned */}
        <View style={styles.headerAsymmetric}>
          <View style={styles.headerTextContainer}>
            <Text style={styles.logoLabel}>Network Monitor</Text>
            <Text style={styles.logo}>Crawly</Text>
            <Text style={styles.subtitle}>Real-time Bitcoin node analytics</Text>
          </View>
          
          {/* Glass pill indicator */}
          <View style={styles.statusPill}>
            <View style={styles.statusDot} />
            <Text style={styles.statusText}>LIVE</Text>
          </View>
        </View>

        {/* Bento Grid - Asymmetric Layout */}
        <View style={styles.bentoGrid}>
          {/* Primary stat - Large, left */}
          <View style={styles.bentoMain}>
            <LinearGradient
              colors={['rgba(247, 147, 26, 0.15)', 'rgba(247, 147, 26, 0.05)']}
              style={styles.bentoGradient}
            >
              <View style={styles.glassBorder} />
              <Text style={styles.bentoLabel}>Listening Nodes</Text>
              <Text style={styles.bentoValueLarge}>
                {stats?.incoming_nodes?.toLocaleString()}
              </Text>
              <View style={styles.changeIndicator}>
                <Text style={styles.changeValue}>+234</Text>
                <Text style={styles.changeLabel}>vs last period</Text>
              </View>
            </LinearGradient>
          </View>

          {/* Secondary stats - Right column */}
          <View style={styles.bentoColumn}>
            <View style={styles.bentoSmall}>
              <LinearGradient
                colors={['rgba(76, 175, 80, 0.15)', 'rgba(76, 175, 80, 0.05)']}
                style={styles.bentoGradient}
              >
                <View style={styles.glassBorder} />
                <Text style={styles.bentoLabel}>Total Nodes</Text>
                <Text style={styles.bentoValue}>
                  {stats?.total_nodes?.toLocaleString()}
                </Text>
              </LinearGradient>
            </View>

            <View style={styles.bentoSmall}>
              <LinearGradient
                colors={['rgba(255, 255, 255, 0.08)', 'rgba(255, 255, 255, 0.02)']}
                style={styles.bentoGradient}
              >
                <View style={styles.glassBorder} />
                <Text style={styles.bentoLabel}>Archive</Text>
                <Text style={styles.bentoValue}>
                  {stats?.archive_nodes?.toLocaleString()}
                </Text>
              </LinearGradient>
            </View>
          </View>
        </View>

        {/* BIP110 Card - Accent color highlight */}
        <View style={styles.accentCardContainer}>
          <LinearGradient
            colors={['rgba(247, 147, 26, 0.20)', 'rgba(247, 147, 26, 0.08)']}
            style={[styles.bentoGradient, styles.accentGradient]}
          >
            <View style={styles.glassBorderAccent} />
            <View style={styles.accentContent}>
              <View>
                <Text style={styles.accentLabel}>BIP110 Signaling</Text>
                <Text style={styles.accentSublabel}>Nodes supporting reduced data softfork</Text>
              </View>
              <Text style={styles.accentValue}>
                {stats?.bip110_nodes?.toLocaleString()}
              </Text>
            </View>
          </LinearGradient>
        </View>

        {/* Liquid Glass Action Button */}
        <TouchableOpacity 
          style={styles.actionButtonContainer}
          onPress={() => navigation.navigate('CheckNode')}
          activeOpacity={0.8}
        >
          <LinearGradient
            colors={['rgba(255, 255, 255, 0.15)', 'rgba(255, 255, 255, 0.05)']}
            style={styles.actionButton}
          >
            <View style={styles.glassBorder} />
            <View style={styles.actionContent}>
              <View style={styles.actionIcon}>
                <View style={styles.iconCircle}>
                  <Text style={styles.iconText}>+</Text>
                </View>
              </View>
              <View style={styles.actionTextContainer}>
                <Text style={styles.actionTitle}>Check Node</Text>
                <Text style={styles.actionSubtitle}>Analyze by IP address</Text>
              </View>
            </View>
          </LinearGradient>
        </TouchableOpacity>

        {/* Protocol Distribution - Clean section */}
        <View style={styles.sectionContainer}>
          <Text style={styles.sectionTitle}>Network Distribution</Text>
          <ProtocolDistribution data={protocolData} />
        </View>

        {/* Software Clients */}
        <View style={styles.sectionContainer}>
          <Text style={styles.sectionTitle}>Top Software</Text>
          <SoftwareClients data={softwareData} />
        </View>

        {/* Charts */}
        <View style={styles.sectionContainer}>
          <Text style={styles.sectionTitle}>Historical Data</Text>
          <ChartCard
            title="Listening Nodes History"
            loadData={loadHistoryData}
            dataKey="incoming_nodes"
            color="#F7931A"
          />
        </View>

        <View style={styles.sectionContainer}>
          <ChartCard
            title="Total Nodes History"
            loadData={loadHistoryData}
            dataKey="total_nodes"
            color="#4CAF50"
          />
        </View>

        <View style={styles.sectionContainer}>
          <SoftwareHistoryChart loadData={loadSoftwareHistory} />
        </View>
        
        {/* Bottom spacing */}
        <View style={styles.bottomSpacing} />
      </ScrollView>
    </SafeAreaView>
  );
};

const styles = StyleSheet.create({
  container: {
    flex: 1,
    backgroundColor: '#0D0D12',
  },
  backgroundGradient: {
    position: 'absolute',
    top: 0,
    left: 0,
    right: 0,
    bottom: 0,
  },
  center: {
    flex: 1,
    justifyContent: 'center',
    alignItems: 'center',
    backgroundColor: '#0D0D12',
  },
  scrollContent: {
    paddingHorizontal: 20,
  },
  
  // Asymmetric Header
  headerAsymmetric: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'flex-start',
    marginTop: 20,
    marginBottom: 32,
  },
  headerTextContainer: {
    flex: 1,
  },
  logoLabel: {
    fontSize: 11,
    fontWeight: '600',
    color: 'rgba(247, 147, 26, 0.8)',
    textTransform: 'uppercase',
    letterSpacing: 2,
    marginBottom: 4,
  },
  logo: {
    fontSize: 40,
    fontWeight: '800',
    color: '#FFFFFF',
    letterSpacing: -1,
    marginBottom: 4,
  },
  subtitle: {
    fontSize: 14,
    color: 'rgba(255, 255, 255, 0.5)',
    fontWeight: '400',
  },
  
  // Status pill
  statusPill: {
    flexDirection: 'row',
    alignItems: 'center',
    backgroundColor: 'rgba(76, 175, 80, 0.15)',
    paddingHorizontal: 12,
    paddingVertical: 6,
    borderRadius: 20,
    borderWidth: 1,
    borderColor: 'rgba(76, 175, 80, 0.3)',
  },
  statusDot: {
    width: 6,
    height: 6,
    borderRadius: 3,
    backgroundColor: '#4CAF50',
    marginRight: 6,
  },
  statusText: {
    fontSize: 11,
    fontWeight: '700',
    color: '#4CAF50',
    letterSpacing: 1,
  },
  
  // Bento Grid - Asymmetric
  bentoGrid: {
    flexDirection: 'row',
    gap: 12,
    marginBottom: 12,
  },
  bentoMain: {
    flex: 1.2,
    aspectRatio: 1,
    borderRadius: 24,
    overflow: 'hidden',
  },
  bentoColumn: {
    flex: 1,
    gap: 12,
  },
  bentoSmall: {
    flex: 1,
    borderRadius: 24,
    overflow: 'hidden',
  },
  bentoGradient: {
    flex: 1,
    padding: 20,
    justifyContent: 'space-between',
    borderRadius: 24,
  },
  glassBorder: {
    position: 'absolute',
    top: 0,
    left: 0,
    right: 0,
    bottom: 0,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: 'rgba(255, 255, 255, 0.08)',
  },
  bentoLabel: {
    fontSize: 13,
    fontWeight: '600',
    color: 'rgba(255, 255, 255, 0.6)',
    textTransform: 'uppercase',
    letterSpacing: 1,
  },
  bentoValueLarge: {
    fontSize: 36,
    fontWeight: '800',
    color: '#FFFFFF',
    letterSpacing: -1,
  },
  bentoValue: {
    fontSize: 24,
    fontWeight: '700',
    color: '#FFFFFF',
  },
  changeIndicator: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 6,
  },
  changeValue: {
    fontSize: 13,
    fontWeight: '700',
    color: '#4CAF50',
  },
  changeLabel: {
    fontSize: 11,
    color: 'rgba(255, 255, 255, 0.4)',
  },
  
  // Accent BIP110 Card
  accentCardContainer: {
    marginBottom: 12,
    borderRadius: 24,
    overflow: 'hidden',
  },
  accentGradient: {
    padding: 20,
  },
  glassBorderAccent: {
    position: 'absolute',
    top: 0,
    left: 0,
    right: 0,
    bottom: 0,
    borderRadius: 24,
    borderWidth: 1,
    borderColor: 'rgba(247, 147, 26, 0.3)',
  },
  accentContent: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
  },
  accentLabel: {
    fontSize: 14,
    fontWeight: '700',
    color: '#FFFFFF',
    textTransform: 'uppercase',
    letterSpacing: 1,
  },
  accentSublabel: {
    fontSize: 12,
    color: 'rgba(255, 255, 255, 0.5)',
    marginTop: 2,
  },
  accentValue: {
    fontSize: 28,
    fontWeight: '800',
    color: '#F7931A',
  },
  
  // Action Button - Liquid Glass
  actionButtonContainer: {
    marginBottom: 24,
    borderRadius: 20,
    overflow: 'hidden',
  },
  actionButton: {
    padding: 20,
    borderRadius: 20,
  },
  actionContent: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 16,
  },
  actionIcon: {
    width: 48,
    height: 48,
    justifyContent: 'center',
    alignItems: 'center',
  },
  iconCircle: {
    width: 40,
    height: 40,
    borderRadius: 20,
    backgroundColor: 'rgba(255, 255, 255, 0.15)',
    justifyContent: 'center',
    alignItems: 'center',
    borderWidth: 1,
    borderColor: 'rgba(255, 255, 255, 0.2)',
  },
  iconText: {
    fontSize: 24,
    fontWeight: '300',
    color: '#FFFFFF',
  },
  actionTextContainer: {
    flex: 1,
  },
  actionTitle: {
    fontSize: 17,
    fontWeight: '700',
    color: '#FFFFFF',
    marginBottom: 2,
  },
  actionSubtitle: {
    fontSize: 13,
    color: 'rgba(255, 255, 255, 0.5)',
  },
  
  // Sections
  sectionContainer: {
    marginBottom: 24,
  },
  sectionTitle: {
    fontSize: 20,
    fontWeight: '700',
    color: '#FFFFFF',
    marginBottom: 16,
    letterSpacing: -0.5,
  },
  
  bottomSpacing: {
    height: 40,
  },
});

export default DashboardScreen;
