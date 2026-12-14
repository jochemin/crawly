import React, { useState } from 'react';
import { View, Text, TextInput, TouchableOpacity, StyleSheet, ScrollView, ActivityIndicator } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { fetchNodeDetails } from '../services/api';

const normalizeAddress = (input) => {
    const trimmed = input.trim();

    // Bracketed IPv6: "[ipv6]" or "[ipv6]:port"
    if (trimmed.startsWith('[')) {
        const closing = trimmed.indexOf(']');
        if (closing !== -1) {
            return trimmed.slice(1, closing);
        }
    }

    // Exactly one colon: IPv4, .onion, .i2p or hostname with port -> drop ":port"
    let address = trimmed;
    if ((address.match(/:/g) || []).length === 1) {
        address = address.slice(0, address.indexOf(':'));
    }

    // Lowercase .onion/.i2p addresses
    const lowerCased = address.toLowerCase();
    if (lowerCased.endsWith('.onion') || lowerCased.endsWith('.i2p')) {
        return lowerCased;
    }

    return address;
};

const CheckNodeScreen = () => {
    const [address, setAddress] = useState('');
    const [node, setNode] = useState(null);
    const [loading, setLoading] = useState(false);
    const [error, setError] = useState('');

    const handleCheck = async () => {
        if (!address.trim()) return;
        setLoading(true);
        setError('');
        setNode(null);
        try {
            const data = await fetchNodeDetails(normalizeAddress(address));
            if (data) {
                setNode(data);
            } else {
                setError('Node not found');
            }
        } catch (err) {
            if (err.status === 404) {
                setError('Node not found. It may not have been discovered yet, or it has been offline for more than 2 days.');
            } else if (err.timeout) {
                setError('The server did not respond. Please try again.');
            } else {
                setError('Could not check the node. Check your connection and try again.');
            }
            console.error(err);
        } finally {
            setLoading(false);
        }
    };

    const formatDate = (dateString) => {
        if (!dateString) return 'N/A';
        try {
            const date = new Date(dateString);
            return date.toLocaleString();
        } catch {
            return dateString;
        }
    };

    return (
        <SafeAreaView style={styles.container} edges={['bottom', 'left', 'right']}>
            <View style={styles.inputContainer}>
                <TextInput
                    style={styles.input}
                    placeholder="IP, [IPv6], .onion or .i2p (port optional)"
                    placeholderTextColor="#888"
                    value={address}
                    onChangeText={setAddress}
                    autoCapitalize="none"
                    autoCorrect={false}
                />
                <TouchableOpacity style={styles.button} onPress={handleCheck} disabled={loading}>
                    {loading ? (
                        <ActivityIndicator color="#1A1A2E" size="small" />
                    ) : (
                        <Text style={styles.buttonText}>Check</Text>
                    )}
                </TouchableOpacity>
            </View>

            <ScrollView style={styles.resultContainer}>
                {error ? <Text style={styles.errorText}>{error}</Text> : null}

                {node && (
                    <View style={styles.detailsCard}>
                        <Text style={styles.sectionTitle}>Node Information</Text>

                        <View style={styles.detailRow}>
                            <Text style={styles.label}>Address</Text>
                            <Text style={styles.value}>{node.address || 'N/A'}</Text>
                        </View>
                        <View style={styles.divider} />

                        <View style={styles.detailRow}>
                            <Text style={styles.label}>First Discovered</Text>
                            <Text style={styles.value}>{formatDate(node.added)}</Text>
                        </View>
                        <View style={styles.divider} />

                        <View style={styles.detailRow}>
                            <Text style={styles.label}>Last Seen</Text>
                            <Text style={styles.value}>{formatDate(node.detected)}</Text>
                        </View>
                        <View style={styles.divider} />

                        <View style={styles.detailRow}>
                            <Text style={styles.label}>Software Client</Text>
                            <Text style={styles.value}>{node.soft || 'Unknown'}</Text>
                        </View>
                        <View style={styles.divider} />

                        <View style={styles.detailRow}>
                            <Text style={styles.label}>Accepts Incoming</Text>
                            <Text style={[
                                styles.value,
                                node.incoming ? styles.positive : styles.negative
                            ]}>
                                {node.incoming ? 'Yes ✓' : 'No ✗'}
                            </Text>
                        </View>
                        <View style={styles.divider} />

                        <View style={styles.detailRow}>
                            <Text style={styles.label}>Country</Text>
                            <Text style={styles.value}>{node.country || 'Unknown'}</Text>
                        </View>
                        <View style={styles.divider} />

                        <View style={styles.detailRow}>
                            <Text style={styles.label}>City</Text>
                            <Text style={styles.value}>{node.city || 'Unknown'}</Text>
                        </View>
                        <View style={styles.divider} />

                        <View style={styles.detailRow}>
                            <Text style={styles.label}>ISP / Organization</Text>
                            <Text style={styles.value}>{node.isp || 'Unknown'}</Text>
                        </View>

                        {node.bip110_signal && (
                            <>
                                <View style={styles.divider} />
                                <View style={styles.bip110Badge}>
                                    <Text style={styles.bip110Text}>🔒 BIP110 Signaling</Text>
                                </View>
                            </>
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
        backgroundColor: '#1A1A2E',
        padding: 16,
    },
    inputContainer: {
        flexDirection: 'row',
        marginBottom: 20,
    },
    input: {
        flex: 1,
        backgroundColor: '#1F4068',
        borderRadius: 12,
        padding: 16,
        marginRight: 12,
        borderWidth: 1,
        borderColor: '#2C3E50',
        fontSize: 16,
        color: '#FFF',
    },
    button: {
        backgroundColor: '#F7931A',
        paddingHorizontal: 24,
        justifyContent: 'center',
        borderRadius: 12,
    },
    buttonText: {
        color: '#1A1A2E',
        fontWeight: 'bold',
        fontSize: 16,
    },
    resultContainer: {
        flex: 1,
    },
    errorText: {
        color: '#E74C3C',
        fontSize: 16,
        marginBottom: 16,
        textAlign: 'center',
    },
    detailsCard: {
        backgroundColor: '#1F4068',
        borderRadius: 16,
        padding: 20,
        elevation: 4,
    },
    sectionTitle: {
        color: '#F7931A',
        fontSize: 18,
        fontWeight: 'bold',
        marginBottom: 16,
    },
    detailRow: {
        flexDirection: 'row',
        justifyContent: 'space-between',
        alignItems: 'center',
        paddingVertical: 12,
    },
    label: {
        color: '#888',
        fontSize: 14,
        fontWeight: '600',
        flex: 1,
    },
    value: {
        color: '#FFF',
        fontSize: 14,
        fontWeight: '500',
        flex: 1.5,
        textAlign: 'right',
    },
    positive: {
        color: '#4CAF50',
        fontWeight: 'bold',
    },
    negative: {
        color: '#E74C3C',
        fontWeight: 'bold',
    },
    divider: {
        height: 1,
        backgroundColor: '#2C3E50',
    },
    bip110Badge: {
        backgroundColor: '#F7931A',
        borderRadius: 8,
        padding: 12,
        marginTop: 12,
        alignItems: 'center',
    },
    bip110Text: {
        color: '#1A1A2E',
        fontWeight: 'bold',
        fontSize: 14,
    },
});

export default CheckNodeScreen;
