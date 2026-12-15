import React from 'react';
import { View, Text, StyleSheet, TouchableOpacity } from 'react-native';
import { colors, spacing, radius, typography } from '../theme';

const TimeFilter = ({ value, onChange }) => {
  const options = [
    { key: '24h', label: '24H' },
    { key: '1w', label: '1W' },
    { key: '1m', label: '1M' },
    { key: '1y', label: '1Y' },
    { key: 'all', label: 'ALL' },
  ];

  return (
    <View style={styles.container}>
      {options.map((option) => (
        <TouchableOpacity
          key={option.key}
          style={[
            styles.button,
            value === option.key && styles.buttonActive
          ]}
          onPress={() => onChange(option.key)}
        >
          <Text style={[
            styles.text,
            value === option.key && styles.textActive
          ]}>
            {option.label}
          </Text>
        </TouchableOpacity>
      ))}
    </View>
  );
};

const styles = StyleSheet.create({
  container: {
    flexDirection: 'row',
    backgroundColor: colors.surfaceAlt,
    borderRadius: radius.md,
    padding: spacing.xs,
    marginHorizontal: spacing.lg,
    marginVertical: spacing.md,
  },
  button: {
    flex: 1,
    paddingVertical: spacing.sm,
    paddingHorizontal: spacing.md,
    borderRadius: radius.sm,
    alignItems: 'center',
  },
  buttonActive: {
    backgroundColor: colors.accent,
  },
  text: {
    ...typography.caption,
    color: colors.textMuted,
    fontWeight: '600',
  },
  textActive: {
    color: colors.accentText,
  },
});

export default TimeFilter;
