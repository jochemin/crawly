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
import { fetchCountries, fetchProviders } from '../services/api';
import { colors, spacing, radius, typography } from '../theme';

const TOP_COUNTRIES = 15;
const TOP_PROVIDERS = 10;
const CONCENTRATION_THRESHOLD = 25;

const flagFromCode = (code) => {
  if (typeof code !== 'string' || !/^[A-Za-z]{2}$/.test(code)) return '🏳️';
  return String.fromCodePoint(
    ...code.toUpperCase().split('').map((char) => 0x1f1e6 + char.charCodeAt(0) - 65)
  );
};

const countryName = (code) => {
  if (typeof code !== 'string' || code.length === 0) return 'Unknown';
  try {
    if (typeof Intl !== 'undefined' && typeof Intl.DisplayNames === 'function') {
      const name = new Intl.DisplayNames(['en'], { type: 'region' }).of(code);
      if (name) return name;
    }
  } catch (err) {
    console.warn('Intl.DisplayNames unavailable, using ISO code instead');
  }
  return code;
};

const formatShare = (value) =>
  Number(value || 0).toLocaleString(undefined, { maximumFractionDigits: 1 });

const GeographyScreen = () => {
  const [countriesData, setCountriesData] = useState(null);
  const [providersData, setProvidersData] = useState(null);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState(null);
  const [showAllCountries, setShowAllCountries] = useState(false);

  const loadData = async () => {
    try {
      const [countries, providers] = await Promise.all([
        fetchCountries(),
        fetchProviders(),
      ]);
      setCountriesData(countries);
      setProvidersData(providers);
      setError(null);
    } catch (err) {
      console.error('Error loading geography data:', err);
      setError(err);
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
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

  if (error && !countriesData && !providersData) {
    return (
      <SafeAreaView style={styles.container}>
        <View style={styles.errorContainer}>
          <Text style={styles.errorText}>Could not load geography data.</Text>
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

  const countries = Array.isArray(countriesData && countriesData.countries)
    ? countriesData.countries
    : [];
  const providers = Array.isArray(providersData && providersData.providers)
    ? providersData.providers
    : [];
  const geolocated = (countriesData && countriesData.geolocated_nodes) || 0;
  const listening = (countriesData && countriesData.listening_nodes) || 0;
  const onionNodes = Math.max(listening - geolocated, 0);
  const top5Share = (providersData && Number(providersData.top5_share)) || 0;
  const top10Share = (providersData && Number(providersData.top10_share)) || 0;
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

  const renderCountryRow = (item) => (
    <View key={item.country} style={styles.row}>
      <Text style={styles.flag}>{flagFromCode(item.country)}</Text>
      <View style={styles.rowContent}>
        <View style={styles.rowHeader}>
          <Text style={styles.rowTitle} numberOfLines={1}>
            {countryName(item.country)}
          </Text>
          <Text style={styles.rowValue}>
            {(item.nodes || 0).toLocaleString()} · {formatShare(item.share)}%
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
          <Text style={styles.rowValue}>
            {(item.nodes || 0).toLocaleString()} · {formatShare(item.share)}%
          </Text>
        </View>
        <Text style={styles.asn} numberOfLines={1}>
          {item.asn ? `AS${item.asn}` : 'No ASN'}
        </Text>
        {renderBar(item.share, maxProviderShare, colors.chart[1])}
      </View>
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
        {error && (countriesData || providersData) && (
          <Text style={styles.warningText}>
            Showing cached data – refresh failed
          </Text>
        )}

        <View style={styles.card}>
          <Text style={styles.cardTitle}>Where are the listening nodes?</Text>
          <Text style={styles.bodyText}>
            {geolocated.toLocaleString()} clearnet nodes geolocated.{' '}
            {onionNodes.toLocaleString()} nodes run on Tor/I2P and cannot be
            located — a good sign for privacy.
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
              {countries.length > TOP_COUNTRIES && (
                <TouchableOpacity
                  style={styles.toggleButton}
                  onPress={() => setShowAllCountries((prev) => !prev)}
                  accessibilityRole="button"
                  accessibilityLabel={
                    showAllCountries
                      ? `Show only the top ${TOP_COUNTRIES} countries`
                      : `Show all ${countries.length} countries`
                  }
                >
                  <Text style={styles.toggleText}>
                    {showAllCountries
                      ? 'Show less'
                      : `Show all (${countries.length.toLocaleString()})`}
                  </Text>
                </TouchableOpacity>
              )}
            </>
          )}
        </View>

        <View style={styles.card}>
          <Text style={styles.cardTitle}>Hosting concentration</Text>
          <Text
            style={[
              styles.bigNumber,
              { color: top5Share > CONCENTRATION_THRESHOLD ? colors.warning : colors.accent },
            ]}
          >
            {formatShare(top5Share)}%
          </Text>
          <Text style={styles.bodyText}>
            of clearnet nodes are hosted by just 5 providers
          </Text>
          <Text style={styles.secondaryText}>
            The top 10 providers hold {formatShare(top10Share)}%
          </Text>
          {top5Share > CONCENTRATION_THRESHOLD && (
            <Text style={styles.warningNote}>
              ⚠️ Node hosting is heavily concentrated in a few providers.
            </Text>
          )}
          {providers.length === 0 ? (
            <Text style={styles.emptyText}>
              No provider data available yet.
            </Text>
          ) : (
            providers.slice(0, TOP_PROVIDERS).map(renderProviderRow)
          )}
        </View>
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
  retryButton: {
    backgroundColor: colors.accent,
    borderRadius: radius.lg,
    paddingVertical: spacing.md,
    paddingHorizontal: spacing.xxl,
    minHeight: 44,
    justifyContent: 'center',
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
  secondaryText: {
    ...typography.caption,
    color: colors.textMuted,
    marginTop: spacing.sm,
  },
  warningNote: {
    ...typography.caption,
    color: colors.warning,
    marginTop: spacing.sm,
    lineHeight: 18,
  },
  emptyText: {
    ...typography.body,
    color: colors.textMuted,
    textAlign: 'center',
    paddingVertical: spacing.lg,
  },
  bigNumber: {
    ...typography.number,
    fontSize: 40,
    marginBottom: spacing.xs,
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

export default GeographyScreen;