import React, { useId, useMemo, useRef, useState } from 'react';
import { View, Text, StyleSheet, PanResponder } from 'react-native';
import Svg, { Path, Line, Circle, Defs, LinearGradient, Stop } from 'react-native-svg';
import { useTheme } from '../theme';
import { formatNumber, formatPct } from '../utils/format';

const MAX_POINTS = 120;
const GUIDE_COUNT = 3;
const PAD = { top: 14, right: 52, bottom: 28, left: 12 };
const BUBBLE_WIDTH = 140;

const clamp = (value, min, max) => Math.min(Math.max(value, min), max);

const fmt = (value) => Number(value).toFixed(2);

// Valor numerico de un punto, o null si no hay dato. Ojo: Number(null) es 0
// y Number.isFinite(0) es true, asi que comprobar solo isFinite convertia las
// horas sin medida (huecos de /api/v2/history) en ceros y la grafica se
// desplomaba hasta el eje.
export const toValue = (v) => {
  if (v === null || v === undefined || v === '') return null;
  const n = Number(v);
  return Number.isFinite(n) ? n : null;
};

export const parseTime = (t) => {
  if (typeof t === 'number') return t;
  if (t instanceof Date) return t.getTime();
  const ms = Date.parse(t);
  return Number.isNaN(ms) ? NaN : ms;
};

// Fritsch-Carlson monotone cubic interpolation: the curve never overshoots
// between neighbouring points. Points are { x, y } sorted by x.
export function monotonePath(points) {
  const n = points.length;
  if (n === 0) return '';
  if (n === 1) return `M ${fmt(points[0].x)} ${fmt(points[0].y)}`;

  const dx = [];
  const slope = [];
  for (let i = 0; i < n - 1; i++) {
    const h = points[i + 1].x - points[i].x;
    dx.push(h);
    slope.push(h !== 0 ? (points[i + 1].y - points[i].y) / h : 0);
  }

  const tangent = new Array(n);
  tangent[0] = slope[0];
  tangent[n - 1] = slope[n - 2];
  for (let i = 1; i < n - 1; i++) {
    if (slope[i - 1] * slope[i] <= 0) {
      tangent[i] = 0;
    } else {
      const w1 = 2 * dx[i] + dx[i - 1];
      const w2 = dx[i] + 2 * dx[i - 1];
      tangent[i] = (w1 + w2) / (w1 / slope[i - 1] + w2 / slope[i]);
    }
  }

  // Limit tangents so each segment stays monotone (|t| <= 3 * |slope|)
  for (let i = 0; i < n - 1; i++) {
    if (slope[i] === 0) {
      tangent[i] = 0;
      tangent[i + 1] = 0;
      continue;
    }
    const a = tangent[i] / slope[i];
    const b = tangent[i + 1] / slope[i];
    const s = a * a + b * b;
    if (s > 9) {
      const tau = 3 / Math.sqrt(s);
      tangent[i] = tau * a * slope[i];
      tangent[i + 1] = tau * b * slope[i];
    }
  }

  let d = `M ${fmt(points[0].x)} ${fmt(points[0].y)}`;
  for (let i = 0; i < n - 1; i++) {
    const h = dx[i];
    const c1x = points[i].x + h / 3;
    const c1y = points[i].y + (tangent[i] * h) / 3;
    const c2x = points[i + 1].x - h / 3;
    const c2y = points[i + 1].y - (tangent[i + 1] * h) / 3;
    d += ` C ${fmt(c1x)} ${fmt(c1y)} ${fmt(c2x)} ${fmt(c2y)} ${fmt(points[i + 1].x)} ${fmt(points[i + 1].y)}`;
  }
  return d;
}

const niceNum = (range, round) => {
  const exponent = Math.floor(Math.log10(range));
  const fraction = range / 10 ** exponent;
  let nice;
  if (round) {
    nice = fraction < 1.5 ? 1 : fraction < 3 ? 2 : fraction < 7 ? 5 : 10;
  } else {
    nice = fraction <= 1 ? 1 : fraction <= 2 ? 2 : fraction <= 5 ? 5 : 10;
  }
  return nice * 10 ** exponent;
};

// Nice rounded axis ticks covering [min, max]; returns at most `count` ticks
// plus the scale bounds they define.
export function niceTicks(min, max, count = GUIDE_COUNT) {
  if (!Number.isFinite(min) || !Number.isFinite(max)) return { ticks: [], lo: 0, hi: 1 };
  if (max === min) {
    min = min - 1;
    max = max + 1;
  }
  let step = niceNum((max - min) / Math.max(1, count - 1), true);
  let lo = Math.floor(min / step) * step;
  let hi = Math.ceil(max / step) * step;
  let ticks = [];
  for (let v = lo; v <= hi + step / 2; v += step) {
    ticks.push(Math.round(v / step) * step);
  }
  while (ticks.length > count) {
    step = niceNum(step * 2, true);
    lo = Math.floor(min / step) * step;
    hi = Math.ceil(max / step) * step;
    ticks = [];
    for (let v = lo; v <= hi + step / 2; v += step) {
      ticks.push(Math.round(v / step) * step);
    }
  }
  return { ticks, lo, hi };
}

// Contiguous runs of finite values, as [start, end] index pairs
const splitRuns = (values) => {
  const runs = [];
  let start = -1;
  for (let i = 0; i <= values.length; i++) {
    const ok = i < values.length && Number.isFinite(values[i]);
    if (ok && start === -1) start = i;
    if (!ok && start !== -1) {
      runs.push([start, i - 1]);
      start = -1;
    }
  }
  return runs;
};

// Evenly spaced sample of the whole range (keeps first and last point)
const sampleIndices = (length, maxPoints) => {
  if (length <= maxPoints) return null;
  const last = length - 1;
  const indices = [];
  for (let i = 0; i < maxPoints; i++) {
    indices.push(Math.round((i * last) / (maxPoints - 1)));
  }
  return indices;
};

// Accepts both APIs:
//  - new: data = [{ t, v }] or series = [{ label, color, data: [{ t, v }] }]
//  - legacy: series = [{ name, color, values }] + parallel timestamps
const normalizeSeries = ({ data, series, timestamps }) => {
  if (Array.isArray(series) && series.length > 0) {
    return series
      .filter((s) => s && (Array.isArray(s.values) || Array.isArray(s.data)))
      .map((s) => {
        const label = s.label != null ? s.label : s.name != null ? s.name : '';
        let points;
        if (Array.isArray(s.data)) {
          points = s.data.map((d) => ({
            t: parseTime(d && d.t),
            v: d ? toValue(d.v) : null,
          }));
        } else {
          const times = Array.isArray(timestamps) ? timestamps : [];
          points = s.values.map((v, i) => ({
            t: parseTime(times[i]),
            v: toValue(v),
          }));
        }
        return { label, color: s.color, points };
      });
  }
  if (Array.isArray(data) && data.length > 0) {
    return [
      {
        label: '',
        color: undefined,
        points: data.map((d) => ({
          t: parseTime(d && d.t),
          v: d ? toValue(d.v) : null,
        })),
      },
    ];
  }
  return [];
};

const LineChart = ({
  data,
  series,
  timestamps,
  height = 200,
  formatValue,
  formatDate,
  share = false,
  guides = true,
}) => {
  const theme = useTheme();
  const [width, setWidth] = useState(0);
  const [activeIndex, setActiveIndex] = useState(null);
  const gradientId = `chartArea${useId().replace(/[^a-zA-Z0-9]/g, '')}`;
  const baseX = useRef(0);

  const fmtValue =
    formatValue ||
    ((value) => (share ? formatPct(value) : formatNumber(value)));
  const fmtDate =
    formatDate ||
    ((date) => date.toLocaleDateString([], { day: 'numeric', month: 'short' }));

  const seriesList = useMemo(() => {
    const normalized = normalizeSeries({ data, series, timestamps });
    if (normalized.length === 0) return [];
    const length = normalized[0].points.length;
    const indices = sampleIndices(length, MAX_POINTS);
    if (!indices) return normalized;
    // Downsample every series with the same indices so they stay aligned
    return normalized.map((s) => ({
      ...s,
      points: indices.map((i) => s.points[i]),
    }));
  }, [data, series, timestamps]);

  const n = seriesList.length > 0 ? seriesList[0].points.length : 0;

  // Stats over all non-null values: first/last point, min, max, total count
  const stats = useMemo(() => {
    let first = null;
    let last = null;
    let min = Infinity;
    let max = -Infinity;
    let nonNullCount = 0;
    for (const s of seriesList) {
      s.points.forEach((p) => {
        if (!Number.isFinite(p.v)) return;
        nonNullCount += 1;
        if (!first) first = p;
        last = p;
        if (p.v < min) min = p.v;
        if (p.v > max) max = p.v;
      });
    }
    return { first, last, min, max, nonNullCount };
  }, [seriesList]);

  const plotW = Math.max(0, width - PAD.left - PAD.right);
  const plotH = Math.max(0, height - PAD.top - PAD.bottom);

  const panResponder = useMemo(() => {
    const hasAnyValue = (i) =>
      seriesList.some((s) => Number.isFinite(s.points[i] && s.points[i].v));

    const updateActive = (x) => {
      if (n === 0 || plotW <= 0) return;
      const ratio = clamp((x - PAD.left) / plotW, 0, 1);
      const center = Math.round(ratio * (n - 1));
      // Nearest index that actually has a value, scanning outwards
      for (let off = 0; off < n; off++) {
        const a = center - off;
        const b = center + off;
        if (a >= 0 && hasAnyValue(a)) {
          setActiveIndex(a);
          return;
        }
        if (b < n && hasAnyValue(b)) {
          setActiveIndex(b);
          return;
        }
      }
    };

    return PanResponder.create({
      onStartShouldSetPanResponder: () => true,
      onMoveShouldSetPanResponder: () => true,
      onPanResponderGrant: (evt, gestureState) => {
        const locationX = evt && evt.nativeEvent ? evt.nativeEvent.locationX : null;
        baseX.current =
          typeof locationX === 'number'
            ? locationX
            : typeof gestureState.x0 === 'number'
              ? gestureState.x0
              : 0;
        updateActive(baseX.current);
      },
      onPanResponderMove: (_evt, gestureState) => {
        updateActive(baseX.current + gestureState.dx);
      },
      onPanResponderRelease: () => setActiveIndex(null),
      onPanResponderTerminate: () => setActiveIndex(null),
      onPanResponderTerminationRequest: () => false,
    });
  }, [seriesList, n, plotW]);

  const layoutReady = width > 0 && plotW > 0 && plotH > 0;

  if (!layoutReady) {
    // Wait for layout; the parent handles loading/empty/error states around us
    return (
      <View style={{ height }} onLayout={(e) => setWidth(e.nativeEvent.layout.width)} />
    );
  }

  if (stats.nonNullCount < 2) {
    return (
      <View
        style={[styles.container, { width, height }]}
        onLayout={(e) => setWidth(e.nativeEvent.layout.width)}
      >
        <Text
          style={[
            styles.emptyText,
            theme.typography.body,
            { color: theme.colors.ink2 },
          ]}
        >
          Not enough history yet - the chart fills in as Crawly collects hourly
          snapshots.
        </Text>
      </View>
    );
  }

  const xFor = (i) =>
    n > 1 ? PAD.left + (i / (n - 1)) * plotW : PAD.left + plotW / 2;

  const scale = niceTicks(stats.min, stats.max, GUIDE_COUNT);
  const yFor = (v) =>
    PAD.top + (1 - (v - scale.lo) / (scale.hi - scale.lo)) * plotH;

  const bottom = PAD.top + plotH;

  // Lines per series; null values break the curve into separate runs.
  // Single series also gets the gradient area under the curve.
  const drawn = seriesList.map((s) => {
    const color = s.color || theme.colors.signal;
    const runs = splitRuns(s.points.map((p) => p.v));
    const paths = [];
    const areas = [];
    const dots = [];
    for (const [a, b] of runs) {
      const pts = [];
      for (let i = a; i <= b; i++) {
        pts.push({ x: xFor(i), y: yFor(s.points[i].v) });
      }
      if (pts.length === 1) {
        // Un punto suelto (p. ej. la primera hora despues de un hueco) no
        // dibuja curva: se marca con un punto para que no parezca que la
        // serie termina antes de tiempo.
        dots.push(pts[0]);
        continue;
      }
      const d = monotonePath(pts);
      paths.push(d);
      if (seriesList.length === 1) {
        areas.push(
          `${d} L ${fmt(pts[pts.length - 1].x)} ${fmt(bottom)} L ${fmt(pts[0].x)} ${fmt(bottom)} Z`
        );
      }
    }
    return { color, paths, areas, dots };
  });

  // Date labels: first, middle, last
  const dateLabels = [];
  const labelIndices =
    n > 2 ? [0, Math.floor((n - 1) / 2), n - 1] : [0, n - 1];
  for (const i of labelIndices) {
    if (dateLabels.some((l) => l.index === i)) continue;
    const p = seriesList[0].points[i];
    const date = new Date(p.t);
    if (Number.isNaN(date.getTime())) continue;
    dateLabels.push({ index: i, x: xFor(i), text: fmtDate(date) });
  }

  // Active point: hairline + dot per series + bubble with value and date
  let active = null;
  if (activeIndex != null && activeIndex >= 0 && activeIndex < n) {
    const rows = seriesList
      .map((s) => ({
        color: s.color || theme.colors.signal,
        label: s.label,
        value: s.points[activeIndex].v,
      }))
      .filter((r) => Number.isFinite(r.value));
    if (rows.length > 0) {
      const point = seriesList[0].points[activeIndex];
      const date = new Date(point.t);
      active = {
        x: xFor(activeIndex),
        rows,
        dateText: Number.isNaN(date.getTime()) ? '' : fmtDate(date),
      };
    }
  }

  const bubbleRows = active ? active.rows.length : 0;
  const bubbleHeight = 56 + bubbleRows * 22;
  const bubbleTop = active
    ? clamp(
        Math.min(...active.rows.map((r) => yFor(r.value))) - bubbleHeight - 10,
        4,
        Math.max(4, height - bubbleHeight - 4)
      )
    : 0;
  const bubbleLeft = active
    ? clamp(active.x - BUBBLE_WIDTH / 2, 4, Math.max(4, width - BUBBLE_WIDTH - 4))
    : 0;

  const { first, last, min, max } = stats;
  const firstDate = first ? new Date(first.t) : null;
  const lastDate = last ? new Date(last.t) : null;
  const accessibilityLabel = [
    'Line chart',
    first && firstDate && !Number.isNaN(firstDate.getTime())
      ? `from ${fmtValue(first.v)} on ${fmtDate(firstDate)}`
      : null,
    last && lastDate && !Number.isNaN(lastDate.getTime())
      ? `to ${fmtValue(last.v)} on ${fmtDate(lastDate)}`
      : null,
    `minimum ${fmtValue(min)}`,
    `maximum ${fmtValue(max)}`,
  ]
    .filter(Boolean)
    .join(', ');

  return (
    <View
      style={[styles.container, { width, height }]}
      onLayout={(e) => setWidth(e.nativeEvent.layout.width)}
      accessible
      accessibilityRole="image"
      accessibilityLabel={accessibilityLabel}
      {...panResponder.panHandlers}
    >
      <Svg width={width} height={height}>
        {seriesList.length === 1 && (
          <Defs>
            <LinearGradient
              id={gradientId}
              x1="0%"
              y1="0%"
              x2="0%"
              y2="100%"
            >
              <Stop offset="0%" stopColor={drawn[0].color} stopOpacity={0.22} />
              <Stop offset="100%" stopColor={drawn[0].color} stopOpacity={0} />
            </LinearGradient>
          </Defs>
        )}

        {guides &&
          scale.ticks.map((tick, i) => (
            <Line
              key={`guide-${i}`}
              x1={PAD.left}
              y1={yFor(tick)}
              x2={PAD.left + plotW}
              y2={yFor(tick)}
              stroke={theme.colors.line}
              strokeWidth={1}
            />
          ))}

        {drawn.map((s, si) =>
          s.areas.map((d, ai) => (
            <Path key={`area-${si}-${ai}`} d={d} fill={`url(#${gradientId})`} stroke="none" />
          ))
        )}

        {drawn.map((s, si) =>
          s.paths.map((d, pi) => (
            <Path
              key={`line-${si}-${pi}`}
              d={d}
              stroke={s.color}
              strokeWidth={2}
              fill="none"
              strokeLinecap="round"
              strokeLinejoin="round"
            />
          ))
        )}

        {drawn.map((s, si) =>
          s.dots.map((p, di) => (
            <Circle key={`spot-${si}-${di}`} cx={p.x} cy={p.y} r={2.5} fill={s.color} />
          ))
        )}

        {active && (
          <>
            <Line
              x1={active.x}
              y1={PAD.top}
              x2={active.x}
              y2={bottom}
              stroke={theme.colors.line}
              strokeWidth={1}
            />
            {active.rows.map((r, ri) => (
              <Circle
                key={`dot-${ri}`}
                cx={active.x}
                cy={yFor(r.value)}
                r={5}
                fill={r.color}
                stroke={theme.colors.surface}
                strokeWidth={2}
              />
            ))}
          </>
        )}
      </Svg>

      {guides &&
        scale.ticks.map((tick, i) => (
          <Text
            key={`guide-label-${i}`}
            style={[
              styles.guideLabel,
              {
                top: yFor(tick) - 9,
                color: theme.colors.ink2,
                fontFamily: theme.fonts.regular,
              },
            ]}
            numberOfLines={1}
          >
            {fmtValue(tick)}
          </Text>
        ))}

      {dateLabels.map(({ x, text }) => (
        <Text
          key={`date-${x}`}
          style={[
            styles.dateLabel,
            {
              left: clamp(x - 30, 2, Math.max(2, width - 62)),
              color: theme.colors.ink2,
              fontFamily: theme.fonts.regular,
            },
          ]}
          numberOfLines={1}
        >
          {text}
        </Text>
      ))}

      {active && (
        <View
          style={[
            styles.bubble,
            {
              left: bubbleLeft,
              top: bubbleTop,
              backgroundColor: theme.colors.surface,
              borderColor: theme.colors.line,
            },
          ]}
          pointerEvents="none"
        >
          <Text
            style={[
              styles.bubbleDate,
              { color: theme.colors.ink2, fontFamily: theme.fonts.regular },
            ]}
            numberOfLines={1}
          >
            {active.dateText}
          </Text>
          {active.rows.map((r, ri) => (
            <View key={`bubble-row-${ri}`} style={styles.bubbleRow}>
              {r.label ? <View style={[styles.bubbleDot, { backgroundColor: r.color }]} /> : null}
              <Text
                style={[
                  styles.bubbleValue,
                  { color: theme.colors.ink, fontFamily: theme.fonts.figure },
                ]}
                numberOfLines={1}
              >
                {r.label ? `${r.label}: ` : ''}
                {fmtValue(r.value)}
              </Text>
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
  emptyText: {
    textAlign: 'center',
    paddingHorizontal: 20,
  },
  guideLabel: {
    position: 'absolute',
    right: 2,
    width: 46,
    textAlign: 'right',
    fontSize: 12,
    fontVariant: ['tabular-nums'],
  },
  dateLabel: {
    position: 'absolute',
    bottom: 4,
    width: 60,
    textAlign: 'center',
    fontSize: 12,
  },
  bubble: {
    position: 'absolute',
    minWidth: 110,
    maxWidth: BUBBLE_WIDTH,
    borderRadius: 10,
    borderWidth: 1,
    paddingHorizontal: 10,
    paddingVertical: 8,
    pointerEvents: 'none',
  },
  bubbleDate: {
    fontSize: 12,
    marginBottom: 2,
  },
  bubbleRow: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  bubbleDot: {
    width: 8,
    height: 8,
    borderRadius: 4,
    marginRight: 6,
  },
  bubbleValue: {
    fontSize: 17,
    lineHeight: 22,
    fontVariant: ['tabular-nums'],
    flexShrink: 1,
  },
});

export default React.memo(LineChart);