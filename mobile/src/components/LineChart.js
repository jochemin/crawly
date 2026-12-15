import React, { useId, useState } from 'react';
import { View, Text, StyleSheet } from 'react-native';
import Svg, { Path, Line, Circle, Defs, LinearGradient, Stop } from 'react-native-svg';
import { colors, spacing, radius, typography } from '../theme';

const MAX_POINTS = 90;
const GRID_LINE_COUNT = 4;
const X_LABEL_COUNT = 4;
const TOOLTIP_WIDTH = 170;

const PADDING = { top: 10, right: 12, bottom: 26, left: 46 };

const clamp = (value, min, max) => Math.min(Math.max(value, min), max);

// Compact axis labels: 27800 -> "27.8k", 2800000 -> "2.8M"
const formatCompact = (value) => {
  const abs = Math.abs(value);
  if (abs >= 1e9) return `${(value / 1e9).toFixed(1)}B`;
  if (abs >= 1e6) return `${(value / 1e6).toFixed(1)}M`;
  if (abs >= 1e3) return `${(value / 1e3).toFixed(1)}k`;
  if (Number.isInteger(value)) return String(value);
  return value.toFixed(1);
};

const formatXLabel = (date, range) => {
  switch (range) {
    case '24h':
      return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
    case '1w':
      return date.toLocaleDateString([], { weekday: 'short' });
    case '1m':
    case '30d':
    case '90d':
      return date.toLocaleDateString([], { day: 'numeric', month: 'short' });
    case '1y':
    case 'all':
    default:
      return date.toLocaleDateString([], { month: 'short', year: '2-digit' });
  }
};

const formatTooltipDate = (date, range) => {
  if (range === '1y' || range === 'all') {
    return date.toLocaleDateString([], { day: 'numeric', month: 'short', year: 'numeric' });
  }
  return date.toLocaleString([], {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    hour: '2-digit',
    minute: '2-digit',
  });
};

// Evenly spaced sample of the WHOLE range (keeps first and last point)
const sampleIndices = (length, maxPoints) => {
  if (length <= maxPoints) return null;
  const last = length - 1;
  const indices = [];
  for (let i = 0; i < maxPoints; i++) {
    indices.push(Math.round((i * last) / (maxPoints - 1)));
  }
  return indices;
};

// Catmull-Rom spline converted to cubic beziers; control points are clamped
// to the plot area so the curve never overshoots into the labels
const buildSmoothPath = (points, top, bottom) => {
  if (points.length === 0) return '';
  if (points.length === 1) return `M ${points[0].x.toFixed(2)} ${points[0].y.toFixed(2)}`;
  let d = `M ${points[0].x.toFixed(2)} ${points[0].y.toFixed(2)}`;
  for (let i = 0; i < points.length - 1; i++) {
    const p0 = points[Math.max(0, i - 1)];
    const p1 = points[i];
    const p2 = points[i + 1];
    const p3 = points[Math.min(points.length - 1, i + 2)];
    const cp1x = p1.x + (p2.x - p0.x) / 6;
    const cp1y = clamp(p1.y + (p2.y - p0.y) / 6, top, bottom);
    const cp2x = p2.x - (p3.x - p1.x) / 6;
    const cp2y = clamp(p2.y - (p3.y - p1.y) / 6, top, bottom);
    d += ` C ${cp1x.toFixed(2)} ${cp1y.toFixed(2)} ${cp2x.toFixed(2)} ${cp2y.toFixed(2)} ${p2.x.toFixed(2)} ${p2.y.toFixed(2)}`;
  }
  return d;
};

const LineChart = ({
  series = [],
  timestamps = [],
  height = 200,
  range = '24h',
  formatValue = formatCompact,
}) => {
  const [width, setWidth] = useState(0);
  const [activeIndex, setActiveIndex] = useState(null);
  const gradientId = `chartArea${useId().replace(/[^a-zA-Z0-9]/g, '')}`;

  const count = timestamps.length;

  // Downsample timestamps and every series with the same indices so they stay aligned
  const indices = sampleIndices(count, MAX_POINTS);
  const sampledTimestamps = indices ? indices.map((i) => timestamps[i]) : timestamps;
  const sampledSeries = series.map((s) => ({
    ...s,
    values: indices ? indices.map((i) => s.values[i]) : s.values,
  }));

  if (count === 0 || sampledSeries.length === 0 || width <= 0) {
    // Parent components render their own loading/empty/error states
    return <View style={{ height }} onLayout={(e) => setWidth(e.nativeEvent.layout.width)} />;
  }

  const plotW = Math.max(0, width - PADDING.left - PADDING.right);
  const plotH = Math.max(0, height - PADDING.top - PADDING.bottom);
  if (plotW <= 0 || plotH <= 0) {
    return <View style={{ height }} onLayout={(e) => setWidth(e.nativeEvent.layout.width)} />;
  }

  // Y domain with 5% padding; start at 0 only when the data is near 0
  let minValue = Infinity;
  let maxValue = -Infinity;
  for (const s of sampledSeries) {
    for (const v of s.values) {
      if (!Number.isFinite(v)) continue;
      if (v < minValue) minValue = v;
      if (v > maxValue) maxValue = v;
    }
  }
  if (!Number.isFinite(minValue) || !Number.isFinite(maxValue)) {
    return null;
  }
  if (maxValue === minValue) maxValue = minValue + 1;
  const ySpan = maxValue - minValue;
  const yPadding = ySpan * 0.05;
  const yMin = minValue <= 0 ? 0 : Math.max(0, minValue - yPadding);
  const yMax = maxValue + yPadding;

  const xFor = (i) => (count > 1 ? PADDING.left + (i / (count - 1)) * plotW : PADDING.left + plotW / 2);
  const yFor = (v) => PADDING.top + (1 - (v - yMin) / (yMax - yMin)) * plotH;

  // Horizontal grid lines and their Y labels
  const gridLines = [];
  const yLabels = [];
  for (let i = 0; i < GRID_LINE_COUNT; i++) {
    const t = i / (GRID_LINE_COUNT - 1);
    gridLines.push(PADDING.top + (1 - t) * plotH);
    yLabels.push({ y: PADDING.top + (1 - t) * plotH, value: yMin + t * (yMax - yMin) });
  }

  // X labels evenly spread over the (downsampled) range
  const xLabels = [];
  const labelCount = Math.min(X_LABEL_COUNT, count);
  for (let i = 0; i < labelCount; i++) {
    const idx = count > 1 ? Math.round((i * (count - 1)) / (labelCount - 1)) : 0;
    if (xLabels.some((l) => l.index === idx)) continue;
    const date = new Date(sampledTimestamps[idx]);
    if (Number.isNaN(date.getTime())) continue;
    xLabels.push({ index: idx, x: xFor(idx), text: formatXLabel(date, range) });
  }

  // Lines: smooth curve per series + subtle gradient area under the first series
  const pointsFor = (values) => values.map((v, i) => ({ x: xFor(i), y: yFor(v) }));
  const firstPoints = pointsFor(sampledSeries[0].values);
  const linePath = buildSmoothPath(firstPoints, PADDING.top, PADDING.top + plotH);
  const areaPath = firstPoints.length > 1
    ? `${linePath} L ${firstPoints[firstPoints.length - 1].x.toFixed(2)} ${(PADDING.top + plotH).toFixed(2)} L ${firstPoints[0].x.toFixed(2)} ${(PADDING.top + plotH).toFixed(2)} Z`
    : '';

  const handleTouch = (event) => {
    const { locationX } = event.nativeEvent;
    const ratio = clamp((locationX - PADDING.left) / plotW, 0, 1);
    setActiveIndex(Math.round(ratio * (count - 1)));
  };

  const hideCursor = () => setActiveIndex(null);

  const activeDate = activeIndex != null ? new Date(sampledTimestamps[activeIndex]) : null;
  const activeValid = activeIndex != null && activeDate && !Number.isNaN(activeDate.getTime());
  const cursorX = activeValid ? xFor(activeIndex) : 0;
  const tooltipLeft = activeValid ? clamp(cursorX - TOOLTIP_WIDTH / 2, 4, Math.max(4, width - TOOLTIP_WIDTH - 4)) : 0;

  return (
    <View
      style={[styles.container, { width: width || undefined, height }]}
      onLayout={(event) => setWidth(event.nativeEvent.layout.width)}
      onStartShouldSetResponder={() => true}
      onResponderGrant={handleTouch}
      onResponderMove={handleTouch}
      onResponderRelease={hideCursor}
      onResponderTerminate={hideCursor}
      onResponderTerminationRequest={() => false}
    >
      <Svg width={width} height={height}>
        <Defs>
          <LinearGradient id={gradientId} x1="0%" y1="0%" x2="0%" y2="100%">
            <Stop offset="0%" stopColor={sampledSeries[0].color} stopOpacity={0.3} />
            <Stop offset="100%" stopColor={sampledSeries[0].color} stopOpacity={0} />
          </LinearGradient>
        </Defs>

        {gridLines.map((y, i) => (
          <Line
            key={`grid-${i}`}
            x1={PADDING.left}
            y1={y}
            x2={PADDING.left + plotW}
            y2={y}
            stroke={colors.border}
            strokeWidth={1}
          />
        ))}

        {areaPath ? <Path d={areaPath} fill={`url(#${gradientId})`} stroke="none" /> : null}

        {sampledSeries.map((s) => (
          <Path
            key={s.name}
            d={buildSmoothPath(pointsFor(s.values), PADDING.top, PADDING.top + plotH)}
            stroke={s.color}
            strokeWidth={2}
            fill="none"
            strokeLinecap="round"
            strokeLinejoin="round"
          />
        ))}

        {activeValid && (
          <>
            <Line
              x1={cursorX}
              y1={PADDING.top}
              x2={cursorX}
              y2={PADDING.top + plotH}
              stroke={colors.textSecondary}
              strokeWidth={1}
              strokeDasharray="4 3"
            />
            {sampledSeries.map((s) => {
              const v = s.values[activeIndex];
              if (!Number.isFinite(v)) return null;
              return (
                <Circle
                  key={`dot-${s.name}`}
                  cx={cursorX}
                  cy={yFor(v)}
                  r={4.5}
                  fill={s.color}
                  stroke={colors.surface}
                  strokeWidth={2}
                />
              );
            })}
          </>
        )}
      </Svg>

      {yLabels.map(({ y, value }, i) => (
        <Text key={`y-${i}`} style={[styles.yLabel, { top: y - 7 }]} numberOfLines={1}>
          {formatValue(value)}
        </Text>
      ))}

      {xLabels.map(({ x, text }, i) => (
        <Text key={`x-${i}`} style={[styles.xLabel, { left: clamp(x - 24, 2, Math.max(2, width - 50)) }]} numberOfLines={1}>
          {text}
        </Text>
      ))}

      {activeValid && (
        <View style={[styles.tooltip, { left: tooltipLeft }]} pointerEvents="none">
          <Text style={styles.tooltipDate} numberOfLines={1}>
            {formatTooltipDate(activeDate, range)}
          </Text>
          {sampledSeries.map((s) => (
            <View key={`tt-${s.name}`} style={styles.tooltipRow}>
              <View style={[styles.tooltipDot, { backgroundColor: s.color }]} />
              <Text style={styles.tooltipName} numberOfLines={1}>{s.name}</Text>
              <Text style={styles.tooltipValue}>{formatValue(s.values[activeIndex])}</Text>
            </View>
          ))}
        </View>
      )}
    </View>
  );
};

const styles = StyleSheet.create({
  container: {
    justifyContent: 'center',
  },
  yLabel: {
    position: 'absolute',
    left: 0,
    width: PADDING.left - 8,
    textAlign: 'right',
    fontSize: 10,
    color: colors.textMuted,
    fontVariant: ['tabular-nums'],
  },
  xLabel: {
    position: 'absolute',
    bottom: 4,
    width: 48,
    textAlign: 'center',
    fontSize: 10,
    color: colors.textMuted,
  },
  tooltip: {
    position: 'absolute',
    top: 6,
    minWidth: 120,
    maxWidth: TOOLTIP_WIDTH,
    backgroundColor: colors.surfaceAlt,
    borderRadius: radius.sm,
    borderWidth: 1,
    borderColor: colors.border,
    padding: spacing.sm,
    pointerEvents: 'none',
    elevation: 6,
  },
  tooltipDate: {
    ...typography.caption,
    color: colors.textSecondary,
    fontWeight: '600',
    marginBottom: 2,
  },
  tooltipRow: {
    flexDirection: 'row',
    alignItems: 'center',
    marginTop: 2,
  },
  tooltipDot: {
    width: 8,
    height: 8,
    borderRadius: 4,
    marginRight: spacing.xs,
  },
  tooltipName: {
    ...typography.caption,
    color: colors.textSecondary,
    flexShrink: 1,
    marginRight: spacing.sm,
  },
  tooltipValue: {
    ...typography.caption,
    color: colors.text,
    fontWeight: '700',
    fontVariant: ['tabular-nums'],
  },
});

export default React.memo(LineChart);