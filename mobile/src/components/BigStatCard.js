import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { colors, spacing, radius, typography } from '../theme';

const BigStatCard = ({ title, value, change, changeLabel, color = colors.accent }) => {
  const hasChange = change !== undefined && change !== null;
  const isZero = hasChange && change === 0;
  const isNegative = hasChange && change < 0;
  // Formato compacto: sin separadores de miles para números grandes
  const formattedValue = value?.toString() || '0';

  return (
    <View style={[styles.card, { borderLeftColor: color }]}>
      <Text style={styles.title} numberOfLines={1} adjustsFontSizeToFit={true}>{title}</Text>
      <Text style={styles.value} numberOfLines={1} adjustsFontSizeToFit={true}>{formattedValue}</Text>
      {hasChange && (
        <View style={styles.changeContainer}>
          <Text style={[
            styles.change,
            isZero ? styles.zeroChange : (isNegative ? styles.negative : styles.positive)
          ]} numberOfLines={1} adjustsFontSizeToFit={true}>
            {isZero ? '0' : `${isNegative ? '↓' : '↑'} ${Math.abs(change).toLocaleString()}`}
          </Text>
          <Text style={styles.changeLabel} numberOfLines={1} adjustsFontSizeToFit={true}>{changeLabel}</Text>
        </View>
      )}
    </View>
  );
};

const styles = StyleSheet.create({
  card: {
    backgroundColor: colors.surface,
    borderRadius: radius.lg,
    paddingVertical: spacing.xl,
    paddingHorizontal: spacing.md,
    margin: spacing.sm,
    borderWidth: 1,
    borderColor: colors.border,
    flex: 1,
    borderLeftWidth: 4,
    elevation: 4,
    shadowColor: '#000',
    shadowOffset: { width: 0, height: 2 },
    shadowOpacity: 0.3,
    shadowRadius: 4,
    minHeight: 120,
    justifyContent: 'center',
  },
  title: {
    ...typography.caption,
    color: colors.textMuted,
    fontWeight: '600',
    textTransform: 'uppercase',
    letterSpacing: 1,
    marginBottom: spacing.sm,
  },
  value: {
    ...typography.h1,
    color: colors.text,
    marginBottom: spacing.sm,
  },
  changeContainer: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  change: {
    fontSize: 14,
    fontWeight: '600',
    marginRight: spacing.xs,
  },
  positive: {
    color: colors.success,
  },
  negative: {
    color: colors.danger,
  },
  zeroChange: {
    color: colors.textMuted,
  },
  changeLabel: {
    ...typography.caption,
    color: colors.textSecondary,
  },
});

export default BigStatCard;
