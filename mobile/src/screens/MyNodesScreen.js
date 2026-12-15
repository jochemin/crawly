import React from 'react';
import { View, Text, StyleSheet } from 'react-native';
import { colors, spacing, typography } from '../theme';

const MyNodesScreen = () => {
    return (
        <View style={styles.container}>
            <Text style={styles.text}>My Nodes</Text>
        </View>
    );
};

const styles = StyleSheet.create({
    container: {
        flex: 1,
        backgroundColor: colors.bg,
        alignItems: 'center',
        justifyContent: 'center',
        padding: spacing.xl,
    },
    text: {
        ...typography.h2,
        color: colors.textSecondary,
    },
});

export default MyNodesScreen;