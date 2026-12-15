import React, { useEffect, useState } from 'react';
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
import { colors, spacing, radius, typography } from '../theme';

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
          <ActivityIndicator size="large" color={colors.accent} />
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
    <View key={item.country} style={styles.row}>
      <Text style={styles.flag}>{flagFromCode(item.country)}</Text>
      <View style={styles.rowContent}>
        <View style={styles.rowHeader}>
          <Text style={styles.rowTitle} numberOfLines={1}>
            {countryName(item.country)}
          </Text>
          <Text style={styles.rowValue}>
            {formatNumber(item.nodes)} · {formatShare(item.share)}%
          </Text>
        </View>
        {renderBar(item.share, maxCountryShare, colors.chart[0])}
      </View>
    </View>
  );

  const renderProviderRow = (item) => (
    <View key={`${item.asn}-${item.isp}`} style={styles.row}>
      <View style={styles.rowContent}>
        <View style={styles.rowHeader}>
          <Text style={styles.rowTitle} numberOfLines={1} ellipsizeMode="tail">
            {item.isp || 'Unknown'}
          </Text>
          {item.hosting && (
            <View style={styles.badge}>
              <Text style={styles.badgeText}>cloud</Text>
            </View>
          )}
          <Text style={styles.rowValue}>
            {formatNumber(item.nodes)} · {formatShare(item.share)}%
          </Text>
        </View>
        <Text style={styles.asn} numberOfLines={1}>
          {item.asn ? `AS${item.asn}` : 'No ASN'}
        </Text>
        {renderBar(item.share, maxProviderShare, colors.chart[1])}
      </View>
    </View>
  );

  const renderClusterRow = (item, index) => (
    <View key={`${item.prefix}-${index}`} style={styles.row}>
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
      </View>
    </View>
  );

  const renderSectionError = (message, onRetry) => (
    <View style={styles.card}>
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
            tintColor={colors.accent}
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

        <View style={styles.keyRow}>
          {keyStats.map((stat) => (
            <View key={stat.label} style={styles.keyItem}>
              <Text style={styles.keyValue}>{stat.value}</Text>
              <Text style={styles.keyLabel}>{stat.label}</Text>
              <Text style={styles.keyHint}>{stat.hint}</Text>
            </View>
          ))}
        </View>

        {decenterError && !decenterData ? (
          renderSectionError(
            'Could not load decentralization data.',
            loadDecentralization
          )
        ) : (
          <>
            <View style={styles.card}>
              <Text style={styles.bodyText}>
                Only clearnet nodes are geolocated:{' '}
                {formatNumber(geolocated)} located.{' '}
                {formatNumber(anonymousCount)} nodes run on Tor/I2P and cannot
                be located — a good sign for privacy.
              </Text>
            </View>

            <View style={styles.card}>
              <Text style={styles.cardTitle}>Cloud vs residential</Text>
              <View style={styles.stackedBar}>
                <View
                  style={[
                    styles.stackedSegment,
                    {
                      flexBasis: `${Math.min(hostingShare, 100)}%`,
                      backgroundColor: colors.chart[0],
                    },
                  ]}
                />
                <View
                  style={[
                    styles.stackedSegment,
                    {
                      flexBasis: `${Math.min(residentialShare, 100)}%`,
                      backgroundColor: colors.chart[1],
                    },
                  ]}
                />
              </View>
              <View style={styles.legendRow}>
                <View
                  style={[styles.legendDot, { backgroundColor: colors.chart[0] }]}
                />
                <Text style={styles.legendText}>
                  Cloud / datacenter · {formatShare(hostingShare)}%
                </Text>
              </View>
              <View style={styles.legendRow}>
                <View
                  style={[styles.legendDot, { backgroundColor: colors.chart[1] }]}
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
            </View>

            <View style={styles.card}>
              <Text style={styles.cardTitle}>Countries</Text>
              {countries.length === 0 ? (
                <Text style={styles.emptyText}>
                  No geolocation data available yet.
                </Text>
              ) : (
                <>
                  {visibleCountries.map(renderCountryRow)}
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

            <View style={styles.card}>
              <Text style={styles.cardTitle}>Providers</Text>
              {providers.length === 0 ? (
                <Text style={styles.emptyText}>
                  No provider data available yet.
                </Text>
              ) : (
                <>
                  {visibleProviders.map(renderProviderRow)}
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
          <View style={styles.card}>
            <Text style={styles.cardTitle}>Suspected clusters</Text>
            <Text style={styles.bigNumber}>
              ~{formatNumber(estimatedOperators)}
            </Text>
            <Text style={styles.bodyText}>
              independent operators, vs {formatNumber(reachableClusters)}{' '}
              reachable nodes
            </Text>
            <View style={styles.clusterStatsRow}>
              <View style={styles.clusterStat}>
                <Text style={styles.clusterStatValue}>
                  {formatNumber(clusterCount)}
                </Text>
                <Text style={styles.keyHint}>clusters detected</Text>
              </View>
              <View style={styles.clusterStat}>
                <Text style={styles.clusterStatValue}>
                  {formatNumber(nodesInClusters)}
                </Text>
                <Text style={styles.keyHint}>nodes in clusters</Text>
              </View>
            </View>
            <Text style={styles.noteText}>
              Groups of ≥5 nodes in the same /24 (/48) with identical software
              and services. Heuristic, may include legitimate setups.
            </Text>
            {clusters.length === 0 ? (
              <Text style={styles.emptyText}>
                No suspected clusters detected.
              </Text>
            ) : (
              clusters.slice(0, TOP_CLUSTERS).map(renderClusterRow)
            )}
          </View>
        )}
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
  errorTextInline: {
    ...typography.body,
    color: colors.textSecondary,
    textAlign: 'center',
    marginBottom: spacing.md,
  },
  retryButton: {
    backgroundColor: colors.accent,
    borderRadius: radius.lg,
    paddingVertical: spacing.md,
    paddingHorizontal: spacing.xxl,
    minHeight: 44,
    justifyContent: 'center',
    alignSelf: 'center',
  },
  retryButtonText: {
    ...typography.h3,
    color: colors.accentText,
  },
  scrollContent: {
    padding: spacing.lg,
    paddingBottom: spacing.xxl,
  },
  warningText: {
    ...typography.caption,
    color: colors.accent,
    textAlign: 'center',
    marginBottom: spacing.sm,
  },
  card: {
    backgroundColor: colors.surface,
    borderRadius: radius.lg,
    borderWidth: 1,
    borderColor: colors.border,
    padding: spacing.lg,
    marginBottom: spacing.lg,
  },
  cardTitle: {
    ...typography.h3,
    color: colors.text,
    marginBottom: spacing.md,
  },
  bodyText: {
    ...typography.body,
    color: colors.textSecondary,
    lineHeight: 22,
  },
  keyRow: {
    flexDirection: 'row',
    gap: spacing.md,
    marginBottom: spacing.lg,
  },
  keyItem: {
    flex: 1,
    backgroundColor: colors.surface,
    borderRadius: radius.lg,
    borderWidth: 1,
    borderColor: colors.border,
    padding: spacing.md,
    alignItems: 'center',
  },
  keyValue: {
    ...typography.number,
    fontSize: 26,
    color: colors.accent,
    marginBottom: spacing.xs,
  },
  keyLabel: {
    ...typography.caption,
    ...typography.h3,
    fontSize: 13,
    color: colors.text,
    textAlign: 'center',
    marginBottom: spacing.xs,
  },
  keyHint: {
    ...typography.caption,
    color: colors.textMuted,
    textAlign: 'center',
    lineHeight: 16,
  },
  stackedBar: {
    flexDirection: 'row',
    height: 14,
    borderRadius: radius.pill,
    backgroundColor: colors.surfaceAlt,
    overflow: 'hidden',
    marginBottom: spacing.md,
  },
  stackedSegment: {
    height: '100%',
  },
  legendRow: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: spacing.sm,
    marginBottom: spacing.xs,
  },
  legendDot: {
    width: 10,
    height: 10,
    borderRadius: radius.pill,
  },
  legendText: {
    ...typography.caption,
    color: colors.textSecondary,
  },
  noteText: {
    ...typography.caption,
    color: colors.textSecondary,
    lineHeight: 18,
    marginTop: spacing.md,
    marginBottom: spacing.sm,
  },
  clusterStatsRow: {
    flexDirection: 'row',
    gap: spacing.md,
    marginTop: spacing.md,
  },
  clusterStat: {
    flex: 1,
    backgroundColor: colors.surfaceAlt,
    borderRadius: radius.md,
    padding: spacing.md,
    alignItems: 'center',
  },
  clusterStatValue: {
    ...typography.number,
    fontSize: 20,
    color: colors.text,
    marginBottom: spacing.xs,
  },
  bigNumber: {
    ...typography.number,
    fontSize: 40,
    color: colors.accent,
    marginBottom: spacing.xs,
  },
  emptyText: {
    ...typography.body,
    color: colors.textMuted,
    textAlign: 'center',
    paddingVertical: spacing.lg,
  },
  row: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingVertical: spacing.md,
    gap: spacing.md,
  },
  flag: {
    fontSize: 24,
    width: 34,
    textAlign: 'center',
  },
  rowContent: {
    flex: 1,
  },
  rowHeader: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    gap: spacing.md,
    marginBottom: spacing.xs,
  },
  rowTitle: {
    ...typography.body,
    color: colors.text,
    flex: 1,
  },
  monoText: {
    fontFamily: 'monospace',
  },
  rowValue: {
    ...typography.caption,
    color: colors.textSecondary,
    fontVariant: ['tabular-nums'],
  },
  asn: {
    ...typography.caption,
    color: colors.textMuted,
    marginBottom: spacing.xs,
  },
  badge: {
    backgroundColor: colors.surfaceAlt,
    borderWidth: 1,
    borderColor: colors.border,
    borderRadius: radius.pill,
    paddingHorizontal: spacing.sm,
    paddingVertical: 2,
    minHeight: 20,
    justifyContent: 'center',
  },
  badgeText: {
    ...typography.caption,
    color: colors.info,
    textTransform: 'lowercase',
  },
  barTrack: {
    height: 6,
    borderRadius: radius.pill,
    backgroundColor: colors.surfaceAlt,
    overflow: 'hidden',
  },
  barFill: {
    height: '100%',
    borderRadius: radius.pill,
  },
  toggleButton: {
    minHeight: 44,
    justifyContent: 'center',
    alignItems: 'center',
    marginTop: spacing.sm,
  },
  toggleText: {
    ...typography.h3,
    color: colors.info,
  },
});

export default DecentralizationScreen;