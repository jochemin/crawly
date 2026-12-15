import React, { useEffect, useMemo, useState } from 'react';
import { View, Text, StyleSheet, ScrollView } from 'react-native';
import { SafeAreaView } from 'react-native-safe-area-context';
import { fetchNonListening } from '../services/api';
import { useTheme } from '../theme';

// Shown while /api/v2/nonlistening loads or if it fails: the estimate is
// derived from the peers that connect to Crawly.
const NONLISTENING_FALLBACK =
  "These nodes never listen for incoming connections, so Crawly cannot see them directly. They are estimated from the nodes that connect to Crawly.";

const SECTIONS = [
  {
    title: 'Reachable nodes',
    paragraphs: [
      'A node counts as reachable when it accepted a connection from Crawly and completed the Bitcoin handshake recently — in the last scan cycle.',
      'Crawly connects from a single server, so nodes that block crawlers are missed.',
    ],
  },
  {
    title: 'How the crawl works',
    paragraphs: [
      'Crawly starts from a list of known nodes and asks each one for the addresses it knows.',
      'It then tries those addresses one by one over IPv4, IPv6, Tor and I2P. Each address is retried on a schedule that backs off when it keeps failing.',
    ],
  },
  {
    title: 'Known addresses',
    paragraphs: [
      'Every address Crawly has heard on the network, including stale, duplicate and fake ones.',
      'It is a ceiling on the number of nodes, not a node count.',
    ],
  },
  {
    title: 'One node, several addresses',
    paragraphs: [
      'A node reachable over IPv4 and Tor is counted once per address today.',
      'Work is under way to estimate unique nodes.',
    ],
  },
  {
    title: "Nodes that don't accept connections",
    paragraphs: null, // filled from /api/v2/nonlistening `method`, else fallback
  },
  {
    title: 'Software and versions',
    paragraphs: [
      'Software names and versions are self-reported by each node, and they can be faked.',
      'Clusters flag groups of similar nodes on the same network block that may share an operator.',
    ],
  },
  {
    title: 'Location and providers',
    paragraphs: [
      'Locations and providers come from IP geolocation (MaxMind GeoLite2).',
      'Tor and I2P nodes have no location.',
    ],
  },
  {
    title: 'Data and privacy',
    paragraphs: [
      'Crawly never lists the IPs of nodes that only connect to it. You can look up a single address to see when it last connected.',
      'The public API and the CSV export only list reachable nodes.',
    ],
  },
];

const MethodologyScreen = () => {
  const theme = useTheme();
  const styles = useMemo(() => makeStyles(theme), [theme]);
  const [nonListeningMethod, setNonListeningMethod] = useState(null);

  useEffect(() => {
    let mounted = true;
    fetchNonListening()
      .then((data) => {
        if (!mounted) return;
        const method = data && data.method;
        if (typeof method === 'string' && method.trim().length > 0) {
          setNonListeningMethod(method);
        }
      })
      .catch((err) => {
        console.error('Error loading non-listening method:', err);
      });
    return () => {
      mounted = false;
    };
  }, []);

  return (
    <SafeAreaView style={styles.container} edges={['bottom', 'left', 'right']}>
      <ScrollView contentContainerStyle={styles.content}>
        {SECTIONS.map((section, sectionIndex) => {
          const paragraphs =
            section.title === "Nodes that don't accept connections"
              ? [nonListeningMethod || NONLISTENING_FALLBACK]
              : section.paragraphs;
          return (
            <View
              key={section.title}
              style={sectionIndex === 0 ? styles.sectionFirst : styles.section}
            >
              <Text
                style={styles.sectionTitle}
                accessibilityRole="header"
              >
                {section.title}
              </Text>
              {paragraphs.map((paragraph, index) => (
                <Text key={index} style={styles.bodyText}>
                  {paragraph}
                </Text>
              ))}
            </View>
          );
        })}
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
    content: {
      paddingHorizontal: theme.spacing.lg,
      paddingTop: theme.spacing.md,
      paddingBottom: theme.spacing.xl,
    },
    section: {
      marginTop: theme.spacing.xl,
    },
    sectionFirst: {
      marginTop: theme.spacing.sm,
    },
    sectionTitle: {
      ...theme.typography.section,
      color: theme.colors.ink,
      marginBottom: theme.spacing.sm,
    },
    bodyText: {
      ...theme.typography.body,
      color: theme.colors.ink2,
      marginBottom: theme.spacing.sm,
    },
  });

export default MethodologyScreen;