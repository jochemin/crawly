import React, { useMemo } from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { useTheme } from '../theme';

const BigStatCard = ({ title, value, change, changeLabel }) => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);

  const hasChange = change !== undefined && change !== null;
  const isZero = hasChange && change === 0;
  const isNegative = hasChange && change < 0;
  const formattedValue = value != null ? value.toLocaleString() : '0';
  const changeText = isZero
    ? '0'
    : `${isNegative ? '-' : '+'}${Math.abs(change).toLocaleString()}`;

  return (
    <View style={styles.card}>
      <Text style={styles.title}>{title}</Text>
      <Text style={styles.value} maxFontSizeMultiplier={1.4}>{formattedValue}</Text>
      {hasChange && (
        <View style={styles.changeContainer}>
          <Text
            style={[
              styles.change,
              isZero ? styles.zeroChange : isNegative ? styles.negative : styles.positive,
            ]}
          >
            {changeText}
          </Text>
          <Text style={styles.changeLabel}>{changeLabel}</Text>
        </View>
      )}
    </View>
  );
};

const makeStyles = (theme) =>
  StyleSheet.create({
    card: {
      flex: 1,
      paddingVertical: theme.spacing.md,
    },
    title: {
      ...theme.typography.label,
      color: theme.colors.ink2,
      marginBottom: theme.spacing.sm,
    },
    value: {
      ...theme.typography.stat,
      color: theme.colors.ink,
    },
    changeContainer: {
      flexDirection: 'row',
      alignItems: 'center',
      gap: theme.spacing.xs,
      marginTop: theme.spacing.sm,
    },
    change: {
      fontFamily: theme.fonts.figure,
      fontSize: 15,
      lineHeight: 20,
      fontVariant: ['tabular-nums'],
    },
    positive: {
      color: theme.colors.up,
    },
    negative: {
      color: theme.colors.down,
    },
    zeroChange: {
      color: theme.colors.ink2,
    },
    changeLabel: {
      ...theme.typography.label,
      color: theme.colors.ink2,
    },
  });

export default React.memo(BigStatCard);