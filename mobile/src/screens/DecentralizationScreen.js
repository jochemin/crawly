import React, { useEffect, useMemo, useState } from 'react';
import {
  View,
  Text,
  StyleSheet,
  ScrollView,
  RefreshControl,
  ActivityIndicator,
  TouchableOpacity,
} from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { fetchDecentralization, fetchClusters } from '../services/api';
import { useTheme } from '../theme';

const TOP_COUNTRIES = 15;
const TOP_PROVIDERS = 15;
const TOP_CLUSTERS = 10;

const flagFromCode = (code) => {
  if (typeof code !== 'string' || !/^[A-Za-z]{2}$/.test(code)) return '🏳️';
  return String.fromCodePoint(
    ...code.toUpperCase().split('').map((char) => 0x1f1e6 + char.charCodeAt(0) - 65)
  );
};

const COUNTRY_NAMES = {
  US: 'United States',
  DE: 'Germany',
  NL: 'Netherlands',
  FR: 'France',
  GB: 'United Kingdom',
  CH: 'Switzerland',
  RU: 'Russia',
  JP: 'Japan',
  CA: 'Canada',
  AU: 'Australia',
  BR: 'Brazil',
  IN: 'India',
  SG: 'Singapore',
  KR: 'South Korea',
  UA: 'Ukraine',
  PL: 'Poland',
  SE: 'Sweden',
  NO: 'Norway',
  FI: 'Finland',
  DK: 'Denmark',
  IT: 'Italy',
  ES: 'Spain',
  CZ: 'Czechia',
  AT: 'Austria',
  BE: 'Belgium',
  IE: 'Ireland',
  IL: 'Israel',
  TR: 'Turkey',
  MX: 'Mexico',
  AR: 'Argentina',
  CL: 'Chile',
  CO: 'Colombia',
  ZA: 'South Africa',
  NZ: 'New Zealand',
  HK: 'Hong Kong',
  TW: 'Taiwan',
  CN: 'China',
  LU: 'Luxembourg',
  RO: 'Romania',
  HU: 'Hungary',
  GR: 'Greece',
  PT: 'Portugal',
};

const countryName = (code) => {
  if (typeof code !== 'string' || code.length === 0) return 'Unknown';
  return COUNTRY_NAMES[code.toUpperCase()] || code;
};

const formatShare = (value) =>
  Number(value || 0).toLocaleString(undefined, { maximumFractionDigits: 1 });

const formatNumber = (value) => Number(value || 0).toLocaleString();

const DecentralizationScreen = () => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);
  const [decenterData, setDecenterData] = useState(null);
  const [clusterData, setClusterData] = useState(null);
  const [decenterError, setDecenterError] = useState(null);
  const [clusterError, setClusterError] = useState(null);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [showAllCountries, setShowAllCountries] = useState(false);
  const [showAllProviders, setShowAllProviders] = useState(false);

  const loadDecentralization = async () => {
    try {
      const data = await fetchDecentralization();
      setDecenterData(data);
      setDecenterError(null);
    } catch (err) {
      console.error('Error loading decentralization data:', err);
      setDecenterError(err);
    }
  };

  const loadClusters = async () => {
    try {
      const data = await fetchClusters();
      setClusterData(data);
      setClusterError(null);
    } catch (err) {
      console.error('Error loading clusters:', err);
      setClusterError(err);
    }
  };

  const loadData = async () => {
    await Promise.allSettled([loadDecentralization(), loadClusters()]);
    setLoading(false);
    setRefreshing(false);
  };

  useEffect(() => {
    loadData();
  }, []);

  const onRefresh = () => {
    setRefreshing(true);
    loadData();
  };

  if (loading) {
    return (
      <SafeAreaView style={styles.container}>
        <View style={styles.center}>
          <ActivityIndicator size="large" color={theme.colors.signal} />
        </View>
      </SafeAreaView>
    );
  }

  if (!decenterData && !clusterData && decenterError && clusterError) {
    return (
      <SafeAreaView style={styles.container}>
        <View style={styles.errorContainer}>
          <Text style={styles.errorText}>Could not load decentralization data.</Text>
          <TouchableOpacity
            style={styles.retryButton}
            onPress={loadData}
            accessibilityRole="button"
            accessibilityLabel="Retry"
          >
            <Text style={styles.retryButtonText}>Retry</Text>
          </TouchableOpacity>
        </View>
      </SafeAreaView>
    );
  }

  const countries = Array.isArray(decenterData && decenterData.countries)
    ? decenterData.countries
    : [];
  const providers = Array.isArray(decenterData && decenterData.providers)
    ? decenterData.providers
    : [];
  const clusters = Array.isArray(clusterData && clusterData.clusters)
    ? clusterData.clusters
    : [];
  const geolocated = Number((decenterData && decenterData.geolocated) || 0);
  const reachable = Number((decenterData && decenterData.reachable) || 0);
  const anonymousCount = Math.max(reachable - geolocated, 0);
  const anonymousShare = Number((decenterData && decenterData.anonymous_share) || 0);
  const hostingShare = Number((decenterData && decenterData.hosting_share) || 0);
  const residentialShare = Number(
    (decenterData && decenterData.residential_share) || 0
  );
  const estimatedOperators = Number(
    (clusterData && clusterData.estimated_operators) || 0
  );
  const reachableClusters = Number((clusterData && clusterData.reachable) || 0);
  const clusterCount = Number((clusterData && clusterData.cluster_count) || 0);
  const nodesInClusters = Number((clusterData && clusterData.nodes_in_clusters) || 0);
  const maxCountryShare = countries.reduce(
    (max, item) => Math.max(max, Number(item.share) || 0),
    0
  );
  const maxProviderShare = providers.reduce(
    (max, item) => Math.max(max, Number(item.share) || 0),
    0
  );
  const maxClusterNodes = clusters.reduce(
    (max, item) => Math.max(max, Number(item.nodes) || 0),
    0
  );
  const visibleCountries = showAllCountries
    ? countries
    : countries.slice(0, TOP_COUNTRIES);
  const visibleProviders = showAllProviders
    ? providers
    : providers.slice(0, TOP_PROVIDERS);

  const keyStats = [
    {
      label: 'Countries for 50%',
      value:
        decenterData && decenterData.nakamoto_country != null
          ? formatNumber(decenterData.nakamoto_country)
          : '—',
      hint: 'fewer = more concentrated',
    },
    {
      label: 'Providers for 50%',
      value:
        decenterData && decenterData.nakamoto_asn != null
          ? formatNumber(decenterData.nakamoto_asn)
          : '—',
      hint: 'fewer = more concentrated',
    },
    {
      label: 'Anonymous networks',
      value: `${formatShare(anonymousShare)}%`,
      hint: 'share of onion / i2p nodes',
    },
  ];

  const renderBar = (share, maxShare, color) => (
    <View style={styles.barTrack}>
      <View
        style={[
          styles.barFill,
          {
            width: `${maxShare > 0
              ? Math.min(((Number(share) || 0) / maxShare) * 100, 100)
              : 0}%`,
            backgroundColor: color,
          },
        ]}
      />
    </View>
  );

  const renderToggle = (showAll, setShowAll, total, limit, plural) => (
    <TouchableOpacity
      style={styles.toggleButton}
      onPress={() => setShowAll((prev) => !prev)}
      accessibilityRole="button"
      accessibilityLabel={
        showAll
          ? `Show only the top ${limit} ${plural}`
          : `Show all ${total.toLocaleString()} ${plural}`
      }
    >
      <Text style={styles.toggleText}>
        {showAll ? 'Show less' : `Show all (${total.toLocaleString()})`}
      </Text>
    </TouchableOpacity>
  );

  const renderCountryRow = (item) => (
    <View style={styles.row}>
      <View style={styles.flagTile}>
        <Text style={styles.flagText}>{flagFromCode(item.country)}</Text>
      </View>
      <View style={styles.rowContent}>
        <View style={styles.rowHeader}>
          <Text style={styles.rowTitle} numberOfLines={1}>
            {countryName(item.country)}
          </Text>
          <Text style={styles.rowValue}>
            {formatNumber(item.nodes)} · {formatShare(item.share)}%
          </Text>
        </View>
        {renderBar(item.share, maxCountryShare, theme.colors.chart[0])}
      </View>
    </View>
  );

  const renderProviderRow = (item) => (
    <View style={styles.row}>
      <View style={styles.rowContent}>
        <View style={styles.rowHeader}>
          <Text style={styles.rowTitle} numberOfLines={1} ellipsizeMode="tail">
            {item.isp || 'Unknown'}
          </Text>
          {item.hosting && (
            <View style={styles.badge}>
              <Text style={styles.badgeText}>Cloud</Text>
            </View>
          )}
          <Text style={styles.rowValue}>
            {formatNumber(item.nodes)} · {formatShare(item.share)}%
          </Text>
        </View>
        <Text style={styles.asn} numberOfLines={1}>
          {item.asn ? `AS${item.asn}` : 'No ASN'}
        </Text>
        {renderBar(item.share, maxProviderShare, theme.colors.chart[1])}
      </View>
    </View>
  );

  const renderClusterRow = (item) => (
    <View style={styles.row}>
      <View style={styles.rowContent}>
        <View style={styles.rowHeader}>
          <Text style={[styles.rowTitle, styles.monoText]} numberOfLines={1}>
            {item.prefix || 'Unknown prefix'}
          </Text>
          <Text style={styles.rowValue}>
            {formatNumber(item.nodes)} nodes
          </Text>
        </View>
        <Text style={styles.asn} numberOfLines={1}>
          {item.soft || 'Unknown software'}
          {item.isp ? ` · ${item.isp}` : ''}
        </Text>
        {renderBar(item.nodes, maxClusterNodes, theme.colors.chart[2])}
      </View>
    </View>
  );

  const renderSectionError = (message, onRetry) => (
    <View style={styles.sectionError}>
      <Text style={styles.errorTextInline}>{message}</Text>
      <TouchableOpacity
        style={styles.retryButton}
        onPress={onRetry}
        accessibilityRole="button"
        accessibilityLabel="Retry"
      >
        <Text style={styles.retryButtonText}>Retry</Text>
      </TouchableOpacity>
    </View>
  );

  return (
    <SafeAreaView style={styles.container}>
      <ScrollView
        refreshControl={
          <RefreshControl
            refreshing={refreshing}
            onRefresh={onRefresh}
            tintColor={theme.colors.signal}
          />
        }
        contentContainerStyle={styles.scrollContent}
      >
        {decenterError && decenterData && (
          <Text style={styles.warningText}>
            Decentralization data is cached – refresh failed
          </Text>
        )}
        {clusterError && clusterData && (
          <Text style={styles.warningText}>
            Cluster data is cached – refresh failed
          </Text>
        )}

        <View style={styles.statsRow}>
          {keyStats.map((stat, index) => (
            <React.Fragment key={stat.label}>
              {index > 0 && <View style={styles.vSeparator} />}
              <View style={styles.statColumn}>
                <Text style={styles.statValue}>{stat.value}</Text>
                <Text style={styles.statLabel}>{stat.label}</Text>
                <Text style={styles.statHint}>{stat.hint}</Text>
              </View>
            </React.Fragment>
          ))}
        </View>

        {decenterError && !decenterData ? (
          renderSectionError(
            'Could not load decentralization data.',
            loadDecentralization
          )
        ) : (
          <>
            <Text style={styles.sectionTitle}>Geolocation</Text>
            <Text style={styles.bodyText}>
              Only clearnet nodes are geolocated:{' '}
              {formatNumber(geolocated)} located.{' '}
              {formatNumber(anonymousCount)} nodes run on Tor/I2P and cannot
              be located — a good sign for privacy.
            </Text>

            <Text style={styles.sectionTitle}>Cloud vs residential</Text>
            <View style={styles.stackedBar}>
              <View
                style={[
                  styles.stackedSegment,
                  {
                    flexBasis: `${Math.min(hostingShare, 100)}%`,
                    backgroundColor: theme.colors.chart[0],
                  },
                ]}
              />
              <View
                style={[
                  styles.stackedSegment,
                  {
                    flexBasis: `${Math.min(residentialShare, 100)}%`,
                    backgroundColor: theme.colors.chart[1],
                  },
                ]}
              />
            </View>
            <View style={styles.legendRow}>
              <View
                style={[styles.legendDot, { backgroundColor: theme.colors.chart[0] }]}
              />
              <Text style={styles.legendText}>
                Cloud / datacenter · {formatShare(hostingShare)}%
              </Text>
            </View>
            <View style={styles.legendRow}>
              <View
                style={[styles.legendDot, { backgroundColor: theme.colors.chart[1] }]}
              />
              <Text style={styles.legendText}>
                Residential · {formatShare(residentialShare)}%
              </Text>
            </View>
            <Text style={styles.bodyText}>
              Share of geolocated nodes by ASN type: known cloud/datacenter
              providers versus residential connections. Lower cloud share
              means nodes run on more independent infrastructure.
            </Text>

            <Text style={styles.sectionTitle}>Countries</Text>
            <View style={styles.group}>
              {countries.length === 0 ? (
                <View style={styles.emptyWrap}>
                  <Text style={styles.emptyText}>
                    No geolocation data available yet.
                  </Text>
                </View>
              ) : (
                <>
                  {visibleCountries.map((item, index) => (
                    <View key={item.country}>
                      {index > 0 && <View style={styles.separator} />}
                      {renderCountryRow(item)}
                    </View>
                  ))}
                  {countries.length > TOP_COUNTRIES &&
                    renderToggle(
                      showAllCountries,
                      setShowAllCountries,
                      countries.length,
                      TOP_COUNTRIES,
                      'countries'
                    )}
                </>
              )}
            </View>

            <Text style={styles.sectionTitle}>Providers</Text>
            <View style={styles.group}>
              {providers.length === 0 ? (
                <View style={styles.emptyWrap}>
                  <Text style={styles.emptyText}>
                    No provider data available yet.
                  </Text>
                </View>
              ) : (
                <>
                  {visibleProviders.map((item, index) => (
                    <View key={`${item.asn}-${item.isp}`}>
                      {index > 0 && <View style={styles.separator} />}
                      {renderProviderRow(item)}
                    </View>
                  ))}
                  {providers.length > TOP_PROVIDERS &&
                    renderToggle(
                      showAllProviders,
                      setShowAllProviders,
                      providers.length,
                      TOP_PROVIDERS,
                      'providers'
                    )}
                </>
              )}
            </View>
          </>
        )}

        {clusterError && !clusterData ? (
          renderSectionError(
            'Could not load cluster data.',
            loadClusters
          )
        ) : (
          <>
            <Text style={styles.sectionTitle}>Suspected clusters</Text>
            <View style={styles.statsRow}>
              <View style={styles.statColumn}>
                <Text style={styles.bigNumber}>
                  ~{formatNumber(estimatedOperators)}
                </Text>
                <Text style={styles.statLabel}>Independent operators</Text>
                <Text style={styles.statHint}>
                  vs {formatNumber(reachableClusters)} reachable nodes
                </Text>
              </View>
              <View style={styles.vSeparator} />
              <View style={styles.statColumn}>
                <Text style={styles.statValue}>
                  {formatNumber(clusterCount)}
                </Text>
                <Text style={styles.statLabel}>Clusters detected</Text>
              </View>
              <View style={styles.vSeparator} />
              <View style={styles.statColumn}>
                <Text style={styles.statValue}>
                  {formatNumber(nodesInClusters)}
                </Text>
                <Text style={styles.statLabel}>Nodes in clusters</Text>
              </View>
            </View>
            <Text style={styles.noteText}>
              Groups of ≥5 nodes in the same /24 (/48) with identical software
              and services. Heuristic, may include legitimate setups.
            </Text>
            <View style={styles.group}>
              {clusters.length === 0 ? (
                <View style={styles.emptyWrap}>
                  <Text style={styles.emptyText}>
                    No suspected clusters detected.
                  </Text>
                </View>
              ) : (
                clusters.slice(0, TOP_CLUSTERS).map((item, index) => (
                  <View key={`${item.prefix}-${index}`}>
                    {index > 0 && <View style={styles.separator} />}
                    {renderClusterRow(item)}
                  </View>
                ))
              )}
            </View>
          </>
        )}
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
      marginBottom: theme.spacing.md,
    },
    errorTextInline: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      textAlign: 'center',
      marginBottom: theme.spacing.md,
    },
    retryButton: {
      minHeight: 44,
      justifyContent: 'center',
      alignItems: 'center',
      backgroundColor: theme.colors.signal,
      borderRadius: theme.radius.pill,
      paddingHorizontal: theme.spacing.xl,
      alignSelf: 'center',
    },
    retryButtonText: {
      fontFamily: theme.fonts.semibold,
      fontSize: 15,
      lineHeight: 20,
      color: theme.colors.onSignal,
    },
    scrollContent: {
      paddingHorizontal: theme.spacing.lg,
      paddingTop: theme.spacing.md,
      paddingBottom: theme.spacing.xl,
    },
    warningText: {
      ...theme.typography.label,
      color: theme.colors.warn,
      textAlign: 'center',
      marginBottom: theme.spacing.sm,
    },
    statsRow: {
      flexDirection: 'row',
      alignItems: 'stretch',
      marginBottom: theme.spacing.lg,
    },
    statColumn: {
      flex: 1,
      alignItems: 'center',
      justifyContent: 'center',
      paddingHorizontal: theme.spacing.sm,
    },
    vSeparator: {
      width: 1,
      backgroundColor: theme.colors.line,
    },
    statValue: {
      ...theme.typography.stat,
      color: theme.colors.ink,
      textAlign: 'center',
      marginBottom: theme.spacing.xs,
    },
    bigNumber: {
      ...theme.typography.stat,
      color: theme.colors.ink,
      textAlign: 'center',
      marginBottom: theme.spacing.xs,
    },
    statLabel: {
      ...theme.typography.label,
      color: theme.colors.ink,
      textAlign: 'center',
      marginBottom: theme.spacing.xs,
    },
    statHint: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      textAlign: 'center',
      lineHeight: 16,
    },
    sectionTitle: {
      ...theme.typography.section,
      color: theme.colors.ink,
      marginTop: theme.spacing.xl,
      marginBottom: theme.spacing.sm,
    },
    bodyText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      lineHeight: 22,
    },
    noteText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      lineHeight: 18,
      marginTop: theme.spacing.md,
      marginBottom: theme.spacing.sm,
    },
    stackedBar: {
      flexDirection: 'row',
      height: 10,
      borderRadius: 5,
      backgroundColor: theme.colors.line,
      overflow: 'hidden',
      marginBottom: theme.spacing.md,
    },
    stackedSegment: {
      height: '100%',
    },
    legendRow: {
      flexDirection: 'row',
      alignItems: 'center',
      gap: theme.spacing.sm,
      marginBottom: theme.spacing.xs,
    },
    legendDot: {
      width: 8,
      height: 8,
      borderRadius: 4,
    },
    legendText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
    },
    group: {
      backgroundColor: theme.colors.surface,
      borderWidth: 1,
      borderColor: theme.colors.line,
      borderRadius: theme.radius.list,
      overflow: 'hidden',
    },
    emptyWrap: {
      paddingVertical: theme.spacing.lg,
      paddingHorizontal: theme.spacing.md,
      alignItems: 'center',
    },
    emptyText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      textAlign: 'center',
    },
    separator: {
      height: 1,
      backgroundColor: theme.colors.line,
    },
    row: {
      flexDirection: 'row',
      alignItems: 'center',
      paddingHorizontal: theme.spacing.md,
      paddingVertical: theme.spacing.md,
      gap: theme.spacing.md,
      minHeight: 56,
    },
    flagTile: {
      width: 36,
      height: 36,
      borderRadius: theme.radius.tile,
      backgroundColor: theme.colors.paper,
      alignItems: 'center',
      justifyContent: 'center',
    },
    flagText: {
      fontSize: 20,
      lineHeight: 24,
      textAlign: 'center',
    },
    rowContent: {
      flex: 1,
    },
    rowHeader: {
      flexDirection: 'row',
      justifyContent: 'space-between',
      alignItems: 'center',
      gap: theme.spacing.md,
      marginBottom: theme.spacing.xs,
    },
    rowTitle: {
      ...theme.typography.body,
      color: theme.colors.ink,
      flexShrink: 1,
    },
    monoText: {
      fontFamily: theme.fonts.figure,
    },
    rowValue: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      fontVariant: ['tabular-nums'],
    },
    asn: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginBottom: theme.spacing.xs,
    },
    badge: {
      borderWidth: 1,
      borderColor: theme.colors.line,
      borderRadius: theme.radius.pill,
      paddingHorizontal: theme.spacing.sm,
      paddingVertical: 2,
      minHeight: 20,
      justifyContent: 'center',
    },
    badgeText: {
      ...theme.typography.label,
      color: theme.colors.ink2,
    },
    barTrack: {
      height: 4,
      borderRadius: 2,
      backgroundColor: theme.colors.line,
      overflow: 'hidden',
    },
    barFill: {
      height: '100%',
      borderRadius: 2,
    },
    toggleButton: {
      minHeight: 44,
      justifyContent: 'center',
      alignItems: 'center',
    },
    toggleText: {
      ...theme.typography.label,
      color: theme.colors.signalText,
    },
    sectionError: {
      borderWidth: 1,
      borderColor: theme.colors.line,
      borderRadius: theme.radius.panel,
      backgroundColor: theme.colors.surface,
      padding: theme.spacing.lg,
      alignItems: 'center',
      marginTop: theme.spacing.lg,
    },
  });

export default DecentralizationScreen;