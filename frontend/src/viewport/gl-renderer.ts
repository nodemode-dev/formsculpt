import { PAINT_FLOATS, type MeshBuffers, type TopologyDelta, type VertexUpdate } from '../engine/service';
import type { OrbitCamera } from './camera';
import { mipChain, type EnvImage } from './environment';
import { invert, lookAt, multiply, ortho } from './math';
import { anyPost, NO_POST, PostFx, type PostSettings } from './post';

const MESH_VS = `#version 300 es
layout(location=0) in vec3 aPos;
layout(location=1) in vec3 aNrm;
layout(location=2) in float aMask;
layout(location=3) in vec3 aCol;
layout(location=4) in vec2 aMat;
layout(location=5) in vec2 aFx;
layout(location=6) in float aReach;
layout(location=7) in float aHeat;
layout(location=8) in vec4 aStrand;
uniform mat4 uViewProj;
uniform mat4 uView;
uniform mat4 uModel;
uniform float uOrtho;
// Above 0 the mesh is strands (hair, brows, lashes): aPos is a point of one, aNrm the side of the head it lies on,
// aStrand its tangent and signed half width, and this one pixel's size at distance 1 (at any distance in a
// parallel view). Each is drawn as a line that faces the viewer and never gets thinner than a pixel.
uniform float uStrand;
// The share of the drawn width a strand thinner than a pixel really fills.
out float vCover;
// The strands' depth pass runs this same shader, and its depths must equal the shaded pass's exactly.
invariant gl_Position;
out vec3 vTan;
out float vReach;
out float vHeat;
out vec3 vNrm;
out vec3 vViewPos;
out vec3 vWorld;
out float vMask;
out vec3 vCol;
out vec2 vMat;
out vec2 vFx;
void main() {
  vReach = aReach;
  vHeat = aHeat;
  vMask = aMask;
  vCol = aCol;
  vMat = aMat;
  vFx = aFx;
  // uModel is the identity except while the transform gizmo previews a move, turn or scale.
  vec4 world = uModel * vec4(aPos, 1.0);
  vNrm = mat3(uView) * (transpose(inverse(mat3(uModel))) * aNrm);
  vViewPos = (uView * world).xyz;
  vWorld = world.xyz;
  vTan = vec3(0.0);
  vCover = 1.0;
  if (uStrand > 0.0) {
    vTan = normalize(mat3(uView) * mat3(uModel) * aStrand.xyz);
    vec3 to = uOrtho > 0.5 ? vec3(0.0, 0.0, 1.0) : normalize(-vViewPos);
    vec3 side = cross(vTan, to);
    float l = length(side);
    side = l > 1e-4 ? side / l : vec3(1.0, 0.0, 0.0);
    float pixel = uStrand * (uOrtho > 0.5 ? 1.0 : length(vViewPos));
    float half_ = abs(aStrand.w) * length(uModel[0].xyz);
    vCover = min(half_ / max(0.5 * pixel, 1e-9), 1.0);
    vViewPos += side * sign(aStrand.w) * max(half_, 0.5 * pixel);
    vWorld = transpose(mat3(uView)) * (vViewPos - uView[3].xyz);
    world = vec4(vWorld, 1.0);
  }
  gl_Position = uViewProj * world;
}`;

/** Strands' depth alone, with the same left-out pixels as MESH_FS, so the shaded pass runs once a pixel and not once
 * for each of the many strands behind it. */
const STRAND_DEPTH_FS = `#version 300 es
precision highp float;
in float vCover;
in vec2 vFx;
uniform float uPainted;
uniform float uBlend;
uniform float uOpacity;
uniform float uCoverOut;
out vec4 outColor;
void main() {
  float opacity = uPainted > 0.5 ? vFx.x : 1.0;
  if (uBlend > 0.5 && uBlend < 1.5) opacity *= uOpacity;
  if (uCoverOut < 0.5) opacity *= vCover;
  if (opacity < 0.999) {
    float gate = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    if (opacity <= gate) discard;
  }
  outColor = vec4(0.0, 0.0, 0.0, uCoverOut > 0.5 ? vCover : 1.0);
}`;

/** Colour grading and tone mapping, shared by the lit mesh shader and the environment background, and the same curves
 * the engine's path render uses (native fsc-paint tone.rs), so the viewport and a render agree. uTone indexes TONES;
 * the grade (white balance, saturation, contrast about mid grey) works on linear light before the curve. */
const TONE_GLSL = `
uniform float uTone;
uniform float uContrast;
uniform float uSaturation;
uniform float uTemperature;
vec3 gradeLight(vec3 c) {
  float t = clamp(uTemperature, -1.0, 1.0);
  c *= vec3(1.0 + 0.18 * t, 1.0 + 0.02 * t, 1.0 - 0.22 * t);
  float luma = dot(c, vec3(0.2126, 0.7152, 0.0722));
  c = max(mix(vec3(luma), c, max(uSaturation, 0.0)), vec3(0.0));
  if (abs(uContrast - 1.0) > 1e-4) c = 0.18 * pow(max(c, vec3(1e-6)) / 0.18, vec3(max(uContrast, 0.0)));
  return c;
}
vec3 agxCurve(vec3 c) {
  const mat3 inset = mat3(0.842479062, 0.042328242, 0.042375655, 0.0784336, 0.878468636, 0.0784336, 0.079223745, 0.079166127, 0.879142974);
  const mat3 outset = mat3(1.196879005, -0.052896852, -0.052971636, -0.098020881, 1.15190313, -0.09804345, -0.099029744, -0.098961177, 1.151073673);
  const float lo = -12.47393;
  const float hi = 4.026069;
  vec3 v = inset * c;
  v = (clamp(log2(max(v, vec3(1e-10))), lo, hi) - lo) / (hi - lo);
  vec3 v2 = v * v;
  vec3 v4 = v2 * v2;
  v = 15.5 * v4 * v2 - 40.14 * v4 * v + 31.96 * v4 - 6.868 * v2 * v + 0.4298 * v2 + 0.1191 * v - 0.00232;
  return clamp(outset * v, 0.0, 1.0);
}
vec3 neutralCurve(vec3 c) {
  const float start = 0.76;
  float x = min(c.r, min(c.g, c.b));
  c -= x < 0.08 ? x - 6.25 * x * x : 0.04;
  float peak = max(c.r, max(c.g, c.b));
  if (peak < start) return c;
  float d = 1.0 - start;
  float newPeak = 1.0 - d * d / (peak + d - start);
  c *= newPeak / peak;
  float g = 1.0 - 1.0 / (0.15 * (peak - newPeak) + 1.0);
  return mix(c, vec3(newPeak), g);
}
vec3 tonemap(vec3 c) {
  c = gradeLight(c);
  vec3 e = vec3(1.0 / 2.2);
  if (uTone > 3.5) return pow(clamp(neutralCurve(c), 0.0, 1.0), e);
  if (uTone > 2.5) return agxCurve(c);
  if (uTone > 1.5) return pow(clamp(c, 0.0, 1.0), e);
  // ACES filmic (Narkowicz's fit).
  if (uTone > 0.5) return pow(clamp((c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14), 0.0, 1.0), e);
  return pow(c / (c + vec3(1.0)), e);
}
`;

const MESH_FS = `#version 300 es
precision highp float;
in vec3 vNrm;
in vec3 vViewPos;
in vec3 vWorld;
in vec3 vTan;
in float vCover;
// 1 while the strands' coverage goes to the multisampled framebuffer through alpha; drawing offscreen for the post
// effects there is none, and a pattern leaves out their share instead.
uniform float uCoverOut;
uniform float uStrand;
// 1 when the object keeps its paint in linear light: the matcaps then show it encoded for the display, and its
// texture, which arrives encoded, is decoded for lit shading. Other paint is used as it is kept, as it always was.
uniform float uLinear;
vec3 encoded(vec3 c) { return mix(1.055 * pow(max(c, vec3(0.0031308)), vec3(1.0 / 2.4)) - 0.055, c * 12.92, lessThanEqual(c, vec3(0.0031308))); }
vec3 decoded(vec3 c) { return mix(pow((c + 0.055) / 1.055, vec3(2.4)), c / 12.92, lessThanEqual(c, vec3(0.04045))); }
uniform vec3 uKeyDir;
uniform vec3 uKeyColor;
uniform float uShadowOn;
uniform mat4 uShadowVP;
uniform sampler2D uShadowMap;
uniform float uShadowBias;
// Added lights beyond the key (linear colours times strength); they cast no shadows. A directional light's
// uExtraDir is its view-space direction; a spot's (uExtraSpot.x 1) is its view-space position, uExtraAim its axis,
// and uExtraSpot.yzw the cosines of its outer and inner half angles and the distance at which it has full strength.
uniform int uExtraCount;
uniform vec3 uExtraDir[3];
uniform vec3 uExtraColor[3];
uniform vec4 uExtraSpot[3];
uniform vec3 uExtraAim[3];
// An added light's direction from a view-space point, and the share of it that arrives there (the engine's
// fsc-paint spot_reach: the cone's fade times the falloff, 1 on the axis at the reference distance).
vec3 extraLight(int i, vec3 pos, out float reach) {
  reach = 1.0;
  if (uExtraSpot[i].x < 0.5) return uExtraDir[i];
  vec3 to = uExtraDir[i] - pos;
  float d = max(length(to), 1e-4);
  vec3 l = to / d;
  float fade = smoothstep(uExtraSpot[i].y, uExtraSpot[i].z, dot(-l, uExtraAim[i]));
  reach = fade * min(uExtraSpot[i].w * uExtraSpot[i].w / (d * d), 16.0);
  return l;
}
// The key light's visibility from its shadow map: a 3 by 3 percentage-closer filter for a soft edge.
float keyShadow() {
  if (uShadowOn < 0.5) return 1.0;
  vec4 c = uShadowVP * vec4(vWorld, 1.0);
  vec3 q = c.xyz / c.w * 0.5 + 0.5;
  if (q.x < 0.0 || q.y < 0.0 || q.x > 1.0 || q.y > 1.0 || q.z > 1.0) return 1.0;
  vec2 texel = 1.0 / vec2(textureSize(uShadowMap, 0));
  float lit = 0.0;
  for (int x = -1; x <= 1; x++)
    for (int y = -1; y <= 1; y++) lit += q.z - uShadowBias <= texture(uShadowMap, q.xy + vec2(x, y) * texel).r ? 1.0 : 0.0;
  return mix(0.25, 1.0, lit / 9.0);
}
uniform float uDepthOn;
uniform float uShadowRange;
uniform float uSss;
uniform vec3 uSssColor;
uniform float uSssRadius;
uniform float uTrans;
uniform float uIor;
// The material's blend (0 opaque, 1 dithered, 2 additive) and its opacity.
uniform float uBlend;
uniform float uOpacity;
// 1 shades each face on its own (smooth shading off): the normal of the face this pixel is on, from the screen-space
// change of its view position, so the topology shows.
uniform float uFlat;
// 1 while screen-space reflections are on: alpha then carries the pixel's reflectivity.
uniform float uReflectOut;
// How much material lies between this point and the key light, in world units, from the light's depth map; -1 when
// there is no map.
float thickness() {
  if (uDepthOn < 0.5) return -1.0;
  vec4 c = uShadowVP * vec4(vWorld, 1.0);
  vec3 q = c.xyz / c.w * 0.5 + 0.5;
  if (q.x < 0.0 || q.y < 0.0 || q.x > 1.0 || q.y > 1.0 || q.z > 1.0) return -1.0;
  return max(q.z - texture(uShadowMap, q.xy).r - uShadowBias, 0.0) * uShadowRange;
}
in float vMask;
in vec3 vCol;
in vec2 vMat;
// Painted opacity (x) and emissive (y).
in vec2 vFx;
uniform vec3 uBase;
uniform float uOrtho;
uniform float uPainted;
uniform float uChecker;
uniform sampler2D uPaintTex;
uniform sampler2D uPaintMr;
uniform float uPaintMrOn;
uniform float uLit;
// 1 normally; below 1 for X-ray, which draws every object see-through.
uniform float uAlpha;
// 1 normally; below 1 darkens an object that is not the active one (the Darken others overlay).
uniform float uDim;
uniform vec4 uCap;
uniform vec3 uTint;
uniform float uEnvOn;
uniform sampler2D uEnv;
uniform float uEnvRot;
uniform float uEnvMaxLod;
uniform float uExposure;
uniform float uLightScale;
uniform mat4 uView;
const float PI_ = 3.14159265;
vec3 envAt(vec3 d, float lod) {
  d = normalize(d);
  float az = atan(d.x, d.z) + uEnvRot;
  float u = fract((az + PI_) / (2.0 * PI_));
  float w = acos(clamp(d.y, -1.0, 1.0)) / PI_;
  return textureLod(uEnv, vec2(u, w), max(lod, 0.0)).rgb;
}
${TONE_GLSL}
uniform float uImage;
uniform sampler2D uMatcap;
uniform float uGuide;
uniform float uGuideOn;
uniform vec3 uGuidePoint;
uniform float uGuideRadius;
uniform float uGuideRing;
uniform float uGuideCopies;
uniform float uGuideReach;
uniform float uReachAttr;
uniform float uHeatOn;
in float vHeat;
uniform float uGuideFall[17];
uniform vec3 uGuideColor;
uniform vec3 uMirror;
uniform float uMirrorLines;
uniform int uRadial;
uniform vec3 uSymCenter;
in float vReach;
out vec4 outColor;
const float PI = 3.14159265;
float axisLine(float d) {
  return 1.0 - smoothstep(0.6, 1.6, abs(d) / max(fwidth(d), 1e-7));
}
vec3 guides(vec3 col) {
  vec3 rel = vWorld - uSymCenter;
  float sector = 2.0 * PI / float(max(uRadial, 1));
  // One pixel's size on the surface, smooth across the places where the nearest copy or sector edge changes (a
  // distance's own fwidth jumps there and drew stray marks).
  float pxw = max(length(fwidth(vWorld)) * 0.7071, 1e-7);
  if (uMirrorLines > 0.5) {
    if (uMirror.x > 0.5) col = mix(col, vec3(0.96, 0.36, 0.36), axisLine(rel.x) * 0.9);
    if (uMirror.y > 0.5) col = mix(col, vec3(0.45, 0.82, 0.4), axisLine(rel.y) * 0.9);
    if (uMirror.z > 0.5) col = mix(col, vec3(0.38, 0.58, 0.98), axisLine(rel.z) * 0.9);
    if (uRadial > 1) {
      float rho = length(rel.xz);
      float t = atan(rel.x, rel.z) / sector - 0.5;
      float d = rho * sin((t - floor(t + 0.5)) * sector);
      float apart = rho * sector / pxw;
      col = mix(col, vec3(0.97, 0.82, 0.54), (1.0 - smoothstep(0.6, 1.6, abs(d) / pxw)) * 0.9 * smoothstep(4.0, 10.0, apart));
    }
  }
  float near = 1e9;
  float mark = 0.0;
  if (uGuideOn > 0.5) {
    vec3 p0 = uGuidePoint - uSymCenter;
    float fpsi = atan(rel.x, rel.z);
    float n = float(max(uRadial, 1));
    for (int m = 0; m < 8; m++) {
      if (((m & 1) != 0 && uMirror.x < 0.5) || ((m & 2) != 0 && uMirror.y < 0.5) || ((m & 4) != 0 && uMirror.z < 0.5)) continue;
      vec3 q = p0 * vec3((m & 1) != 0 ? -1.0 : 1.0, (m & 2) != 0 ? -1.0 : 1.0, (m & 4) != 0 ? -1.0 : 1.0);
      float qpsi = atan(q.x, q.z);
      float rho = length(q.xz);
      float k0 = uRadial > 1 ? floor((fpsi - qpsi) / sector + 0.5) : 0.0;
      for (int j = -1; j <= 1; j++) {
        if (uRadial <= 1 && j != 0) continue;
        float k = k0 + float(j);
        float a = qpsi + k * sector;
        float d = distance(rel, vec3(rho * sin(a), q.y, rho * cos(a)));
        near = min(near, d);
        float ring = 1.0 - smoothstep(0.7, 1.7, abs(d - uGuideRadius) / pxw);
        float pin = 1.0 - smoothstep(2.5, 3.5, d / pxw);
        bool own = m == 0 && mod(k, n) < 0.5;
        mark = max(mark, max(ring, pin) * (own ? 1.0 : 0.6 * uGuideCopies));
      }
    }
  }
  if (uGuideReach > 0.5 && uGuideOn > 0.5) {
    float w = 0.0;
    if (uReachAttr > 0.5) {
      w = vReach;
    } else if (near < uGuideRadius) {
      float x = near / uGuideRadius * 16.0;
      int k = int(floor(x));
      w = mix(uGuideFall[k], uGuideFall[min(k + 1, 16)], fract(x)) * (1.0 - clamp(vMask, 0.0, 1.0));
    }
    col = mix(col, uGuideColor, clamp(w, 0.0, 1.0) * 0.5);
  }
  if (uGuideRing > 0.5) col = mix(col, uGuideColor, mark);
  return col;
}
vec3 light(vec3 n, vec3 v, vec3 l, vec3 radiance, vec3 albedo, float rough, float metal) {
  vec3 h = normalize(l + v);
  float ndl = max(dot(n, l), 0.0);
  float ndv = max(dot(n, v), 1e-3);
  float ndh = max(dot(n, h), 0.0);
  float a = rough * rough;
  float a2 = a * a;
  float d = a2 / (PI * pow(ndh * ndh * (a2 - 1.0) + 1.0, 2.0));
  float k = (rough + 1.0) * (rough + 1.0) / 8.0;
  float g = (ndl / (ndl * (1.0 - k) + k)) * (ndv / (ndv * (1.0 - k) + k));
  vec3 f0 = mix(vec3(0.04), albedo, metal);
  vec3 f = f0 + (1.0 - f0) * pow(1.0 - max(dot(h, v), 0.0), 5.0);
  vec3 spec = d * g * f / (4.0 * ndl * ndv + 1e-4);
  vec3 kd = (1.0 - f) * (1.0 - metal);
  return (kd * albedo / PI + spec) * radiance * ndl;
}
// One light on a strand, as the engine's fsc-paint strands.rs shades it: the diffuse part wraps with the side of the
// head it lies on, and two highlights sit either side of the mirror cone, white at the surface and the hair's own
// colour after a pass through it (Kajiya and Kay 1989; Marschner and others 2003).
vec3 strandLight(vec3 t, vec3 o, vec3 v, vec3 l, vec3 color) {
  float tl = clamp(dot(t, l), -1.0, 1.0);
  float wrap = pow(clamp(0.5 + 0.5 * dot(o, l), 0.0, 1.0), 1.3);
  vec3 h = normalize(l + v + vec3(1e-5));
  float a = dot(normalize(t + o * 0.12), h);
  float b = dot(normalize(t - o * 0.16), h);
  float most = max(max(color.r, color.g), max(color.b, 1e-3));
  float first = pow(max(1.0 - a * a, 0.0), 60.0);
  float second = pow(max(1.0 - b * b, 0.0), 18.0);
  return color * sqrt(max(1.0 - tl * tl, 0.0)) * wrap + (vec3(0.045) * first + color / most * 0.11 * sqrt(most) * second) * wrap;
}
void main() {
  // Painted opacity draws as a screen-door: a fixed noise per pixel decides which fragments stay, so see-through
  // parts need no sorting and keep writing depth where they are drawn.
  // A painted texture keeps opacity in its alpha.
  float opacity = uPainted > 0.5 ? (uChecker > 1.5 ? texture(uPaintTex, vCol.xy).a : vFx.x) : 1.0;
  // A dithered material leaves out the same pattern by its own opacity, on top of painted opacity.
  if (uBlend > 0.5 && uBlend < 1.5) opacity *= uOpacity;
  if (uStrand > 0.0 && uCoverOut < 0.5) opacity *= vCover;
  if (opacity < 0.999) {
    float gate = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
#ifndef STRANDS
    if (opacity <= gate) discard;
#endif
  }
  bool strand = uStrand > 0.0;
  vec3 n = uFlat > 0.5 && !strand ? normalize(cross(dFdx(vViewPos), dFdy(vViewPos))) : normalize(vNrm);
  vec3 v = uOrtho > 0.5 ? vec3(0.0, 0.0, 1.0) : normalize(-vViewPos);
  vec3 tangent = strand ? normalize(vTan) : vec3(0.0);
  vec3 outward = n;
  if (strand) n = normalize(outward * 0.75 + normalize(v - tangent * dot(v, tangent) + vec3(1e-5)) * 0.45);
  if (dot(n, v) < 0.0) n = -n;
  vec3 albedo = uPainted > 0.5 ? (uLinear > 0.5 && uLit < 0.5 && uChecker < 0.5 ? encoded(vCol) : vCol) : uBase;
  if (uChecker > 1.5) {
    albedo = texture(uPaintTex, vCol.xy).rgb;
    if (uLinear > 0.5 && uLit > 0.5) albedo = decoded(albedo);
  } else if (uChecker > 0.5) {
    vec2 cell = floor(fract(vCol.xy) * 16.0);
    albedo = mod(cell.x + cell.y, 2.0) < 0.5 ? vec3(0.86, 0.86, 0.84) : vec3(0.18, 0.2, 0.24);
    float tile = floor(vCol.x) + 10.0 * floor(vCol.y);
    if (tile > 0.5) albedo *= mix(vec3(1.0), 0.6 + 0.4 * cos(6.2832 * (tile * 0.17 + vec3(0.0, 0.33, 0.67))), 0.6);
    if (vCol.x < 0.0 || vCol.x >= 10.0 || vCol.y < 0.0) albedo = vec3(0.85, 0.25, 0.2);
  }
  vec3 col;
  float reflectivity = 0.0;
  if (uLit > 0.5 && strand) {
    col = strandLight(tangent, outward, v, uKeyDir, albedo) * uKeyColor * keyShadow();
    for (int i = 0; i < 3; i++) if (i < uExtraCount) {
      float reach;
      vec3 l = extraLight(i, vViewPos, reach);
      if (reach > 0.0) col += strandLight(tangent, outward, v, l, albedo) * uExtraColor[i] * reach;
    }
    col += strandLight(tangent, outward, v, normalize(vec3(0.6, 0.1, 0.5)), albedo) * vec3(0.55, 0.62, 0.75);
    col += strandLight(tangent, outward, v, normalize(vec3(0.0, 0.35, -1.0)), albedo) * 0.9;
    col *= uLightScale / PI;
    vec3 around = uEnvOn > 0.5 ? envAt(transpose(mat3(uView)) * outward, uEnvMaxLod - 1.0) : mix(vec3(0.16, 0.15, 0.14), vec3(0.42, 0.45, 0.5), outward.y * 0.5 + 0.5);
    col += around * albedo;
    col = tonemap(col * uExposure);
  } else if (uLit > 0.5) {
    float rough = clamp(vMat.x, 0.05, 1.0);
    float metal = clamp(vMat.y, 0.0, 1.0);
    if (uChecker > 1.5 && uPaintMrOn > 0.5) {
      // The texture's roughness-metal map: roughness in green, metalness in blue, per texel.
      vec3 mr = texture(uPaintMr, vCol.xy).rgb;
      rough = clamp(mr.g, 0.05, 1.0);
      metal = clamp(mr.b, 0.0, 1.0);
    }
    col = light(n, v, uKeyDir, uKeyColor, albedo, rough, metal) * keyShadow();
    for (int i = 0; i < 3; i++) if (i < uExtraCount) {
      float reach;
      vec3 l = extraLight(i, vViewPos, reach);
      if (reach > 0.0) col += light(n, v, l, uExtraColor[i] * reach, albedo, rough, metal);
    }
    col += light(n, v, normalize(vec3(0.6, 0.1, 0.5)), vec3(0.55, 0.62, 0.75), albedo, rough, metal);
    col += light(n, v, normalize(vec3(0.0, 0.35, -1.0)), vec3(0.9), albedo, rough, metal);
    if (uSss > 0.0) {
      // Subsurface: key light wraps past the terminator tinted, and passes through parts thinner than the radius when
      // lit from behind (thickness from the light's depth map; a view-angle guess without one).
      float ndl = dot(n, uKeyDir);
      float w = 0.6 * uSss;
      float wrap = max((ndl + w) / (1.0 + w), 0.0) - max(ndl, 0.0);
      float t = thickness();
      float through = t >= 0.0 ? exp(-t / max(uSssRadius, 1e-4)) : pow(clamp(dot(v, -uKeyDir), 0.0, 1.0), 3.0) * 0.5;
      // Only surfaces turned away from the light pass it through, fading in past the terminator so there is no seam.
      through *= smoothstep(0.0, 0.6, -ndl);
      col = mix(col, col * mix(vec3(1.0), uSssColor, 0.35), uSss * 0.5);
      col += (uSssColor * albedo * wrap / PI + uSssColor * through * 0.35) * uKeyColor * uSss;
    }
    col *= uLightScale;
    vec3 f0 = mix(vec3(0.04), albedo, metal);
    if (uEnvOn > 0.5) {
      // Image-based light: diffuse from a blurred mip along the normal, reflections from a mip chosen by roughness,
      // weighted by an analytic fit of the split-sum BRDF (Karis), all in world space.
      mat3 toWorld = transpose(mat3(uView));
      vec3 wn = toWorld * n;
      vec3 wr = toWorld * reflect(-v, n);
      vec3 diffuse = envAt(wn, uEnvMaxLod - 1.0) * albedo * (1.0 - metal);
      const vec4 c0 = vec4(-1.0, -0.0275, -0.572, 0.022);
      const vec4 c1 = vec4(1.0, 0.0425, 1.04, -0.04);
      vec4 r = rough * c0 + c1;
      float ndv = max(dot(n, v), 1e-3);
      float a004 = min(r.x * r.x, exp2(-9.28 * ndv)) * r.x + r.y;
      vec2 ab = vec2(-1.04, 1.04) * a004 + r.zw;
      vec3 specular = envAt(wr, rough * (uEnvMaxLod - 2.0)) * (f0 * ab.x + ab.y);
      col += diffuse + specular;
    } else {
      vec3 sky = mix(vec3(0.16, 0.15, 0.14), vec3(0.42, 0.45, 0.5), n.y * 0.5 + 0.5);
      col += sky * (albedo * (1.0 - metal) + f0 * (1.0 - rough * 0.7));
    }
    if (uTrans > 0.0) {
      // Transmission: what lies behind (the environment, or the sky without one) refracted through the surface at the
      // index of refraction and tinted by its colour, with the Fresnel reflection kept on top.
      float ft = pow((uIor - 1.0) / (uIor + 1.0), 2.0);
      float fres = ft + (1.0 - ft) * pow(1.0 - max(dot(n, v), 0.0), 5.0);
      vec3 wd = transpose(mat3(uView)) * refract(-v, n, 1.0 / uIor);
      vec3 behind = uEnvOn > 0.5 ? envAt(wd, rough * (uEnvMaxLod - 2.0)) : mix(vec3(0.16, 0.15, 0.14), vec3(0.42, 0.45, 0.5), wd.y * 0.5 + 0.5) * 1.6;
      col = mix(col, behind * albedo + col * fres, uTrans * (1.0 - fres));
    }
    col = tonemap(col * uExposure);
    // How much this pixel mirrors what is around it, for screen-space reflections: Fresnel at the view angle (from a
    // dielectric's 4 percent up to a metal's full), weighed by smoothness.
    float mirror0 = mix(0.04, 1.0, metal);
    float mirror = mirror0 + (1.0 - mirror0) * pow(1.0 - max(dot(n, v), 0.0), 5.0);
    reflectivity = clamp(mirror * (1.0 - rough) * (1.0 - rough), 0.0, 1.0);
  } else if (uImage > 0.5) {
    // An image matcap: the view-space normal looks up the sphere picture; paint tints it.
    vec2 uv = n.xy * 0.49 + 0.5;
    vec3 cap = texture(uMatcap, vec2(uv.x, 1.0 - uv.y)).rgb;
    col = uPainted > 0.5 ? cap * albedo * 1.25 : cap;
  } else {
    vec3 r = reflect(-v, n);
    vec2 m = r.xy / (2.0 * sqrt(r.x * r.x + r.y * r.y + (r.z + 1.0) * (r.z + 1.0))) + 0.5;
    float key = clamp(dot(n, uKeyDir), 0.0, 1.0) * keyShadow() * dot(uKeyColor, vec3(0.1282));
    float fill = clamp(dot(n, normalize(vec3(0.6, 0.1, 0.5))), 0.0, 1.0) * 0.25;
    for (int i = 0; i < 3; i++) if (i < uExtraCount) {
      float reach;
      vec3 l = extraLight(i, vViewPos, reach);
      fill += clamp(dot(n, l), 0.0, 1.0) * reach * dot(uExtraColor[i], vec3(0.1282)) * uCap.x;
    }
    float rim = pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 3.0) * uCap.w;
    float spec = pow(clamp(1.0 - distance(m, vec2(0.34, 0.68)) * 2.2, 0.0, 1.0), uCap.z) * uCap.y;
    float cavity = mix(0.55, 1.0, smoothstep(-0.2, 0.9, n.y * 0.5 + 0.5));
    vec3 base = albedo * uTint;
    col = base * (0.18 + key * uCap.x + fill) * cavity + (vec3(rim) + spec * mix(vec3(1.0), uTint, 0.6));
    col = pow(col, vec3(1.0 / 1.1));
  }
  // Emissive paint glows in its own colour whatever the light or matcap.
  if (uPainted > 0.5 && vFx.y > 0.0) col = mix(col, (uLinear > 0.5 && uLit < 0.5 ? albedo : pow(albedo, vec3(1.0 / 2.2))) * 1.15, clamp(vFx.y, 0.0, 1.0));
  col = mix(col, col * vec3(0.32, 0.34, 0.4), clamp(vMask, 0.0, 1.0) * 0.85);
  // The weight heat view: the picked joint's weight from deep blue (none) through green and yellow to red (all),
  // over the shading so the form still reads.
  if (uHeatOn > 0.5) {
    float h = clamp(vHeat, 0.0, 1.0);
    vec3 ramp = h < 0.5 ? mix(vec3(0.05, 0.1, 0.55), vec3(0.1, 0.8, 0.3), h * 2.0) : mix(vec3(0.95, 0.85, 0.1), vec3(0.9, 0.1, 0.08), h * 2.0 - 1.0);
    col = mix(col, ramp * (0.45 + 0.55 * dot(col, vec3(0.333))), 0.75);
  }
  if (uGuide > 0.5) col = guides(col);
  // An additive material is drawn with additive blending after everything else, scaled by its opacity.
  // With screen-space reflections on (drawing offscreen, never in X-ray), alpha carries the reflectivity instead; an
  // additive surface adds none.
  float a = uReflectOut > 0.5 ? (uBlend > 1.5 ? 0.0 : reflectivity) : uAlpha;
  if (uStrand > 0.0 && uCoverOut > 0.5) a = vCover;
  outColor = vec4(col * uDim * (uBlend > 1.5 ? uOpacity : 1.0), a);
}`;

/** The same shader for strands whose depth is drawn first: that pass has already left the pixels out, and a shader
 * with no discard lets the graphics driver skip hidden strands before shading them. */
const STRAND_FS = MESH_FS.replace('#version 300 es', '#version 300 es\n#define STRANDS');

/** What every mesh draw of one frame shares. */
interface Frame {
  camera: OrbitCamera;
  height: number;
  view: Float32Array;
  vp: Float32Array;
  toView: (d: [number, number, number]) => [number, number, number];
  keyView: [number, number, number];
  env: { tex: WebGLTexture; levels: number } | null;
  shadowMap: Float32Array | null;
  shadowVP: Float32Array | null;
  post: boolean;
  objects: [number, GpuMesh][];
}

export const SHADINGS: Record<string, { lit: boolean; cap: [number, number, number, number]; tint: [number, number, number] }> = {
  clay: { lit: false, cap: [0.75, 0.45, 6, 0.35], tint: [1, 1, 1] },
  terracotta: { lit: false, cap: [0.95, 0.4, 7, 0.3], tint: [1.08, 0.74, 0.46] },
  wax: { lit: false, cap: [0.85, 0.7, 10, 0.2], tint: [1.0, 0.55, 0.5] },
  pearl: { lit: false, cap: [0.6, 0.6, 4, 0.7], tint: [1.0, 0.97, 0.95] },
  bronze: { lit: false, cap: [0.45, 0.9, 14, 0.25], tint: [0.85, 0.6, 0.38] },
  gray: { lit: false, cap: [0.8, 0.25, 4, 0.2], tint: [0.78, 0.78, 0.82] },
  pbr: { lit: true, cap: [0, 0, 1, 0], tint: [1, 1, 1] },
};

/** Colour, roughness, metalness, opacity, emissive: the engine's default paint. */
const PAINT_DEFAULT = [0.8, 0.8, 0.8, 0.5, 0.0, 1.0, 0.0];
const PF = PAINT_FLOATS;

interface GpuMesh {
  vao: WebGLVertexArrayObject;
  buffers: WebGLBuffer[];
  count: number;
  revision: number;
  cpu: MeshBuffers;
  paintBuf: WebGLBuffer | null;
  /** The indices actually drawn (hidden triangles left out) and the source triangle of each drawn one. */
  drawn: Uint32Array;
  drawnTris: Uint32Array;
  /** De-indexed copy for showing face groups: an indexed mesh cannot give each triangle its own colour. */
  expanded: Expanded | null;
  /** A per-corner copy carrying UVs for the checker view, or null. */
  checker: Expanded | null;
  /** The object's painted texture, drawn through the per-corner UV copy when present. */
  paintTexture: WebGLTexture | null;
  /** The painted texture's roughness-metal map (green, blue), drawn with it in lit shading. */
  paintMr: WebGLTexture | null;
  /** Bounds at upload, for fitting the shadow map (strokes move vertices only a little). */
  lo: [number, number, number];
  hi: [number, number, number];
  /** Edges for the wireframe overlay, built when it is first shown; they share the position buffer, so strokes move
   * them too. */
  lines: { vao: WebGLVertexArrayObject; buf: WebGLBuffer; count: number } | null;
  /** Vertices and triangles the GPU buffers have room for; topology deltas grow them with room to spare. */
  vroom: number;
  troom: number;
  /** The vertex lists of the stroke updates since the last upload, and whether any carried paint: every update in a
   * frame lands in one upload of the runs they touched. */
  dirty: { verts: Uint32Array[]; paint: boolean } | null;
  /** Each vertex's corners in `drawn` (`list[start[v]..start[v + 1]]`), built the first time a stroke changes a mesh
   * shown through a de-indexed copy; cleared when a topology delta replaces `drawn`. */
  cornersOf: { start: Uint32Array; list: Uint32Array } | null;
  /** A strand mesh's points as the strand drawing reads them, and what they were built from. */
  strand: { vao: WebGLVertexArrayObject; bufs: WebGLBuffer[]; points: number; edits: number } | null;
  /** Which upload this is, and how many updates and deltas it took since: what the shadow map was drawn from. */
  serial: number;
  edits: number;
}

/** A view of `n` items on `view`'s storage when it has room from its start, else a copy with half again as much. */
function roomy<T extends Float32Array | Uint32Array>(view: T, n: number, make: (size: number) => T): T {
  const room = view.buffer.byteLength / view.BYTES_PER_ELEMENT;
  if (view.byteOffset === 0 && room >= n) return new (view.constructor as new (b: ArrayBufferLike, o: number, l: number) => T)(view.buffer, 0, n);
  const out = make(Math.ceil(n * 1.5));
  out.set(view.subarray(0, Math.min(view.length, n)) as never);
  return out.subarray(0, n) as T;
}

/** Sorted item indices as runs to upload: items closer than 64 apart share a run, and past 256 runs it is one. */
function runs(sorted: Uint32Array, extra: [number, number] | null): [number, number][] {
  const out: [number, number][] = [];
  for (let k = 0; k < sorted.length; k++) {
    const v = sorted[k];
    const last = out[out.length - 1];
    if (last && v - last[1] <= 64) last[1] = Math.max(last[1], v);
    else out.push([v, v]);
  }
  if (extra && extra[1] >= extra[0]) out.push(extra);
  if (out.length <= 256) return out;
  return [[Math.min(...out.map((r) => r[0])), Math.max(...out.map((r) => r[1]))]];
}

/** Each of `n` vertices' corners in `drawn`, as offsets and one list. */
function cornerLists(drawn: Uint32Array, n: number): { start: Uint32Array; list: Uint32Array } {
  const start = new Uint32Array(n + 1);
  for (let k = 0; k < drawn.length; k++) if (drawn[k] < n) start[drawn[k] + 1]++;
  for (let v = 0; v < n; v++) start[v + 1] += start[v];
  const fill = start.slice(0, n);
  const list = new Uint32Array(start[n]);
  for (let k = 0; k < drawn.length; k++) if (drawn[k] < n) list[fill[drawn[k]]++] = k;
  return { start, list };
}

interface Expanded {
  vao: WebGLVertexArrayObject;
  buffers: WebGLBuffer[];
  corners: number;
  pos: Float32Array;
  nrm: Float32Array;
  msk: Float32Array;
}

/** A distinct pastel per group: hues spaced by the golden ratio so neighbouring ids never look alike. */
export function groupColor(g: number): [number, number, number] {
  const h = (g * 0.6180339887) % 1;
  const s = 0.45;
  const l = 0.66;
  const k = (n: number): number => (n + h * 12) % 12;
  const a = s * Math.min(l, 1 - l);
  const f = (n: number): number => l - a * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1));
  return [f(0), f(8), f(4)];
}

function compile(gl: WebGL2RenderingContext, vs: string, fs: string): WebGLProgram {
  const program = gl.createProgram();
  for (const [type, src] of [[gl.VERTEX_SHADER, vs], [gl.FRAGMENT_SHADER, fs]] as const) {
    const shader = gl.createShader(type);
    if (!shader) throw new Error('shader allocation failed');
    gl.shaderSource(shader, src);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? 'shader compile failed');
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) ?? 'link failed');
  return program;
}

export class GlRenderer {
  readonly kind = 'webgl2';
  private gl: WebGL2RenderingContext;
  private meshProgram: WebGLProgram;
  private meshes = new Map<number, GpuMesh>();
  private gradientProgram: WebGLProgram;
  private floorProgram: WebGLProgram;
  backdrop: Backdrop = { mode: 'gradient', top: [0.235, 0.235, 0.255], bottom: [0.09, 0.09, 0.1], mid: 0.55, vignette: 0.35, grid: true, gridColor: [0.62, 0.62, 0.66] };
  /** A 1 by 1 texture bound when no image matcap is in use, so the sampler is never incomplete. */
  private blank: WebGLTexture;
  /** The background program, its empty VAO, and a 1 by 1 black environment bound when none is in use. */
  private bgProgram: WebGLProgram;
  private bgVao: WebGLVertexArrayObject;
  private blankEnv: WebGLTexture;
  private clear: [number, number, number] = [0.11, 0.106, 0.114];
  active: number | null = null;

  constructor(canvas: HTMLCanvasElement) {
    const gl = canvas.getContext('webgl2', { antialias: true, alpha: false, preserveDrawingBuffer: false });
    if (!gl) throw new Error('WebGL2 is not available');
    this.gl = gl;
    this.samples = gl.getContextAttributes()?.antialias === true;
    this.meshProgram = this.program = compile(gl, MESH_VS, MESH_FS);
    this.bgProgram = compile(gl, BG_VS, BG_FS);
    this.gradientProgram = compile(gl, BG_VS, GRADIENT_FS);
    this.floorProgram = compile(gl, BG_VS, FLOOR_FS);
    this.bgVao = gl.createVertexArray();
    this.blankEnv = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.blankEnv);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([0, 0, 0, 255]));
    gl.enable(gl.DEPTH_TEST);
    this.blank = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.blank);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([128, 128, 128, 255]));
  }

  setClearColor(css: string): void {
    const m = /^#?([0-9a-f]{6})$/i.exec(css.trim());
    if (!m) return;
    const v = parseInt(m[1], 16);
    this.clear = [((v >> 16) & 255) / 255, ((v >> 8) & 255) / 255, (v & 255) / 255];
  }

  /** The studio gradient behind the scene, drawn at the far plane with the depth test off. */
  private drawGradient(width: number, height: number): void {
    const gl = this.gl;
    const b = this.backdrop;
    const p = this.gradientProgram;
    gl.disable(gl.DEPTH_TEST);
    gl.depthMask(false);
    gl.useProgram(p);
    gl.uniform3fv(gl.getUniformLocation(p, 'uTop'), b.top);
    gl.uniform3fv(gl.getUniformLocation(p, 'uBottom'), b.bottom);
    gl.uniform1f(gl.getUniformLocation(p, 'uMid'), b.mid);
    gl.uniform1f(gl.getUniformLocation(p, 'uVignette'), b.vignette);
    gl.uniform2f(gl.getUniformLocation(p, 'uSize'), width, height);
    gl.bindVertexArray(this.bgVao);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.depthMask(true);
    gl.enable(gl.DEPTH_TEST);
  }

  /** The floor grid: an infinite plane at y = 0 traced per pixel, lines that stay one pixel wide at any distance, a
   *  scale that follows the camera distance (blending between powers of ten), fading with distance and at grazing
   *  angles so a side view shows no line clutter; the x axis red, the z axis blue. Drawn behind the meshes. */
  private drawFloor(camera: OrbitCamera, vp: Float32Array): void {
    const inv = invert(vp);
    if (!inv) return;
    const gl = this.gl;
    const p = this.floorProgram;
    const eye = camera.eye();
    const t = camera.target;
    const dir = [t[0] - eye[0], t[1] - eye[1], t[2] - eye[2]];
    const len = Math.hypot(dir[0], dir[1], dir[2]) || 1;
    const level = Math.log10(Math.max(camera.distance * 0.6, 1e-4));
    const base = Math.floor(level);
    gl.disable(gl.DEPTH_TEST);
    gl.depthMask(false);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.useProgram(p);
    gl.uniformMatrix4fv(gl.getUniformLocation(p, 'uInvViewProj'), false, inv);
    gl.uniform3f(gl.getUniformLocation(p, 'uEye'), eye[0], eye[1], eye[2]);
    gl.uniform3f(gl.getUniformLocation(p, 'uViewDir'), dir[0] / len, dir[1] / len, dir[2] / len);
    gl.uniform1f(gl.getUniformLocation(p, 'uOrtho'), camera.orthographic ? 1 : 0);
    gl.uniform1f(gl.getUniformLocation(p, 'uScale'), 10 ** base);
    gl.uniform1f(gl.getUniformLocation(p, 'uFrac'), level - base);
    gl.uniform1f(gl.getUniformLocation(p, 'uFade'), camera.distance * (camera.orthographic ? 12 : 7));
    gl.uniform3fv(gl.getUniformLocation(p, 'uLine'), this.backdrop.gridColor);
    gl.uniform1f(gl.getUniformLocation(p, 'uAlpha'), 0.32);
    gl.bindVertexArray(this.bgVao);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.disable(gl.BLEND);
    gl.depthMask(true);
    gl.enable(gl.DEPTH_TEST);
  }

  /** Previews a transform of one object (column-major 4 by 4) until its new geometry arrives; null clears it. */
  setPreview(id: number, matrix: Float32Array | null): void {
    if (matrix) this.previews.set(id, matrix);
    else this.previews.delete(id);
  }

  private previews = new Map<number, Float32Array>();

  upload(mesh: MeshBuffers): void {
    const gl = this.gl;
    // New geometry replaces any gizmo preview in the same frame, so the object never jumps back.
    this.previews.delete(mesh.id);
    // The painted texture outlives the mesh it was on: sending its pixels again for a mesh that only moved stalls.
    const old = this.meshes.get(mesh.id);
    const [paintTexture, paintMr] = [old?.paintTexture ?? null, old?.paintMr ?? null];
    if (old) old.paintTexture = old.paintMr = null;
    this.remove(mesh.id);
    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    const pos = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, pos);
    gl.bufferData(gl.ARRAY_BUFFER, mesh.positions, gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0);
    const nrm = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, nrm);
    gl.bufferData(gl.ARRAY_BUFFER, mesh.normals, gl.STATIC_DRAW);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 0, 0);
    const idx = gl.createBuffer();
    const msk = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, msk);
    gl.bufferData(gl.ARRAY_BUFFER, mesh.mask, gl.DYNAMIC_DRAW);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 1, gl.FLOAT, false, 0, 0);
    const tris = mesh.indices.length / 3;
    const hidden = mesh.hidden && mesh.hidden.length === tris ? mesh.hidden : null;
    let shown = tris;
    if (hidden) for (let t = 0; t < tris; t++) if (hidden[t]) shown--;
    const drawn = hidden ? new Uint32Array(shown * 3) : new Uint32Array(mesh.indices);
    const drawnTris = new Uint32Array(shown);
    for (let t = 0, k = 0; t < tris; t++) {
      if (hidden && hidden[t]) continue;
      if (hidden) drawn.set(mesh.indices.subarray(t * 3, t * 3 + 3), k * 3);
      drawnTris[k++] = t;
    }
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, idx);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, drawn, gl.STATIC_DRAW);
    const paint = mesh.paint ? new Float32Array(mesh.paint) : null;
    const paintBuf = paint ? this.paintBuffer(paint) : null;
    gl.bindVertexArray(null);
    const groups = mesh.groups && mesh.groups.length === tris ? new Uint32Array(mesh.groups) : null;
    const cpu: MeshBuffers = { ...mesh, positions: new Float32Array(mesh.positions), normals: new Float32Array(mesh.normals), mask: new Float32Array(mesh.mask), paint, groups, hidden: null };
    const lo: [number, number, number] = [Infinity, Infinity, Infinity];
    const hi: [number, number, number] = [-Infinity, -Infinity, -Infinity];
    for (let i = 0; i < cpu.positions.length; i += 3) {
      for (let c = 0; c < 3; c++) {
        const x = cpu.positions[i + c];
        if (x < lo[c]) lo[c] = x;
        if (x > hi[c]) hi[c] = x;
      }
    }
    const gpu: GpuMesh = { vao, buffers: paintBuf ? [pos, nrm, idx, msk, paintBuf] : [pos, nrm, idx, msk], count: drawn.length, revision: mesh.revision, cpu, paintBuf, drawn, drawnTris, expanded: null, checker: null, paintTexture, paintMr, lo, hi, lines: null, vroom: cpu.mask.length, troom: drawn.length / 3, dirty: null, cornersOf: null, strand: null, serial: ++this.uploads, edits: 0 };
    this.meshes.set(mesh.id, gpu);
    if (this.showGroups && groups) gpu.expanded = this.expand(gpu);
  }

  private showGroups = false;

  /** Shows each face group in its own colour (meshes without groups draw as usual). */
  setShowGroups(on: boolean): void {
    this.showGroups = on;
    for (const m of this.meshes.values()) {
      if (on && m.cpu.groups && !m.expanded) m.expanded = this.expand(m);
      if (!on && m.expanded) this.dropExpanded(m);
    }
  }

  private expand(m: GpuMesh, given?: Float32Array): Expanded {
    const gl = this.gl;
    const corners = m.drawn.length;
    const col = given ?? new Float32Array(corners * 3);
    if (!given) {
      const groups = m.cpu.groups as Uint32Array;
      for (let k = 0; k < m.drawnTris.length; k++) {
        const c = groupColor(groups[m.drawnTris[k]]);
        for (let j = 0; j < 3; j++) col.set(c, (k * 3 + j) * 3);
      }
    }
    const ex: Expanded = { vao: gl.createVertexArray(), buffers: [], corners, pos: new Float32Array(corners * 3), nrm: new Float32Array(corners * 3), msk: new Float32Array(corners) };
    gl.bindVertexArray(ex.vao);
    const attrib = (loc: number, size: number, data: Float32Array): void => {
      const buf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, buf);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
      gl.enableVertexAttribArray(loc);
      gl.vertexAttribPointer(loc, size, gl.FLOAT, false, 0, 0);
      ex.buffers.push(buf);
    };
    this.fillExpanded(m, ex);
    attrib(0, 3, ex.pos);
    attrib(1, 3, ex.nrm);
    attrib(2, 1, ex.msk);
    attrib(3, 3, col);
    gl.bindVertexArray(null);
    return ex;
  }

  private fillExpanded(m: GpuMesh, ex: Expanded): void {
    const { positions, normals, mask } = m.cpu;
    for (let k = 0; k < ex.corners; k++) {
      const v = m.drawn[k];
      ex.pos[k * 3] = positions[v * 3];
      ex.pos[k * 3 + 1] = positions[v * 3 + 1];
      ex.pos[k * 3 + 2] = positions[v * 3 + 2];
      ex.nrm[k * 3] = normals[v * 3];
      ex.nrm[k * 3 + 1] = normals[v * 3 + 1];
      ex.nrm[k * 3 + 2] = normals[v * 3 + 2];
      ex.msk[k] = mask[v];
    }
  }

  /** Brings the de-indexed copies up to date with the CPU arrays after the sorted vertices `verts` changed: only their
   * corners (through `cornersOf`), uploaded by runs, rather than every corner of the mesh. */
  private refreshExpanded(m: GpuMesh, verts: Uint32Array): void {
    if (!m.expanded && !m.checker) return;
    const gl = this.gl;
    const { start, list } = m.cornersOf ?? (m.cornersOf = cornerLists(m.drawn, m.cpu.mask.length));
    let total = 0;
    for (let i = 0; i < verts.length; i++) if (verts[i] + 1 < start.length) total += start[verts[i] + 1] - start[verts[i]];
    const touched = new Uint32Array(total);
    let at = 0;
    for (let i = 0; i < verts.length; i++) {
      const v = verts[i];
      if (v + 1 >= start.length) continue;
      touched.set(list.subarray(start[v], start[v + 1]), at);
      at += start[v + 1] - start[v];
    }
    touched.sort();
    const { positions, normals, mask } = m.cpu;
    const spans = runs(touched, null);
    for (const ex of [m.expanded, m.checker]) {
      if (!ex) continue;
      for (let i = 0; i < touched.length; i++) {
        const k = touched[i];
        const v = m.drawn[k];
        ex.pos[k * 3] = positions[v * 3];
        ex.pos[k * 3 + 1] = positions[v * 3 + 1];
        ex.pos[k * 3 + 2] = positions[v * 3 + 2];
        ex.nrm[k * 3] = normals[v * 3];
        ex.nrm[k * 3 + 1] = normals[v * 3 + 1];
        ex.nrm[k * 3 + 2] = normals[v * 3 + 2];
        ex.msk[k] = mask[v];
      }
      const [pos, nrm, msk] = ex.buffers;
      for (const [lo, hi] of spans) {
        const c = hi - lo + 1;
        gl.bindBuffer(gl.ARRAY_BUFFER, pos);
        gl.bufferSubData(gl.ARRAY_BUFFER, lo * 12, ex.pos, lo * 3, c * 3);
        gl.bindBuffer(gl.ARRAY_BUFFER, nrm);
        gl.bufferSubData(gl.ARRAY_BUFFER, lo * 12, ex.nrm, lo * 3, c * 3);
        gl.bindBuffer(gl.ARRAY_BUFFER, msk);
        gl.bufferSubData(gl.ARRAY_BUFFER, lo * 4, ex.msk, lo, c);
      }
    }
  }

  private dropExpanded(m: GpuMesh): void {
    if (!m.expanded) return;
    m.expanded.buffers.forEach((b) => this.gl.deleteBuffer(b));
    this.gl.deleteVertexArray(m.expanded.vao);
    m.expanded = null;
  }

  /** A check that turns true once the GPU has finished everything sent so far (or the context is lost). */
  fence(): () => boolean {
    const gl = this.gl;
    let sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    gl.flush();
    return () => {
      if (!sync || gl.isContextLost()) return true;
      if (gl.getSyncParameter(sync, gl.SYNC_STATUS) !== gl.SIGNALED) return false;
      gl.deleteSync(sync);
      sync = null;
      return true;
    };
  }

  hasPaintTexture(id: number): boolean {
    return !!this.meshes.get(id)?.paintTexture;
  }

  /**
   * A painted texture for one object, drawn through its per-corner UV copy (set that first with setChecker); null
   * removes it (and its roughness-metal map). The image replaces the previous one in the same GL texture; `mr`, when
   * given, does the same for the roughness-metal map on unit 4.
   */
  setPaintTexture(id: number, image: TexImageSource | null, mr?: TexImageSource): boolean {
    const m = this.meshes.get(id);
    if (!m) return false;
    const gl = this.gl;
    if (!image) {
      if (m.paintTexture) gl.deleteTexture(m.paintTexture);
      if (m.paintMr) gl.deleteTexture(m.paintMr);
      m.paintTexture = null;
      m.paintMr = null;
      return true;
    }
    const upload = (tex: WebGLTexture, unit: number, source: TexImageSource): void => {
      gl.activeTexture(unit);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, source);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    };
    m.paintTexture = m.paintTexture ?? gl.createTexture();
    upload(m.paintTexture, gl.TEXTURE3, image);
    if (mr) {
      m.paintMr = m.paintMr ?? gl.createTexture();
      upload(m.paintMr, gl.TEXTURE4, mr);
    }
    gl.activeTexture(gl.TEXTURE0);
    return true;
  }

  private dropChecker(m: GpuMesh): void {
    if (!m.checker) return;
    m.checker.buffers.forEach((b) => this.gl.deleteBuffer(b));
    this.gl.deleteVertexArray(m.checker.vao);
    m.checker = null;
  }

  /**
   * UV checker on one object: per-corner UVs (two floats per triangle corner, in index order, as get_uvs returns them)
   * ride in the colour attribute of a per-corner copy and the fragment shader draws a 16 by 16 checker from them.
   * Null turns it off. Only the revision the UVs came from is drawn; a new upload drops the checker.
   */
  setChecker(id: number, uvs: Float32Array | null): boolean {
    const m = this.meshes.get(id);
    if (!m) return false;
    this.dropChecker(m);
    if (!uvs) return true;
    if (uvs.length < m.drawnTris.length * 6) return false;
    const col = new Float32Array(m.drawn.length * 3);
    for (let k = 0; k < m.drawnTris.length; k++) {
      const tri = m.drawnTris[k];
      for (let j = 0; j < 3; j++) {
        col[(k * 3 + j) * 3] = uvs[(tri * 3 + j) * 2];
        col[(k * 3 + j) * 3 + 1] = uvs[(tri * 3 + j) * 2 + 1];
      }
    }
    m.checker = this.expand(m, col);
    return true;
  }

  private paintBuffer(paint: Float32Array): WebGLBuffer {
    const gl = this.gl;
    const buf = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(gl.ARRAY_BUFFER, paint, gl.DYNAMIC_DRAW);
    gl.enableVertexAttribArray(3);
    gl.vertexAttribPointer(3, 3, gl.FLOAT, false, PF * 4, 0);
    gl.enableVertexAttribArray(4);
    gl.vertexAttribPointer(4, 2, gl.FLOAT, false, PF * 4, 12);
    gl.enableVertexAttribArray(5);
    gl.vertexAttribPointer(5, 2, gl.FLOAT, false, PF * 4, 20);
    return buf;
  }

  private shading = 'clay';
  /** Objects shaded differently from the rest of the view, by id. */
  private perObject = new Map<number, string>();
  /** Image matcaps by name (`img:<file>`), sampled with the view-space normal. */
  private matcaps = new Map<string, WebGLTexture>();

  /** Draws every object in the active object's clay instead of the others in a neutral grey (the tablet layout). */
  oneClay = false;

  /** Shades the whole view (clearing per-object choices), or only the object `id` when given. */
  setShading(name: string, id?: number): void {
    if (id === undefined) {
      this.shading = name;
      this.perObject.clear();
    } else this.perObject.set(id, name);
  }

  shadingOf(id: number): string {
    return this.perObject.get(id) ?? this.shading;
  }

  private materials = new Map<number, ObjectMaterial>();

  /** The view's Smooth shading (Nomad's global option); objects set to on or off override it, auto follows it. */
  smoothShading = true;
  private smoothOf = new Map<number, boolean>();

  /** An object's smooth shading as the engine stores it: on, off, or auto (follow the view). Returns whether the
   * drawing changes. */
  setSmooth(id: number, value: 'auto' | 'on' | 'off'): boolean {
    const was = this.smoothOf.get(id);
    if (value === 'auto') return this.smoothOf.delete(id);
    const on = value === 'on';
    this.smoothOf.set(id, on);
    return was !== on;
  }

  /** The strand drawing's buffers for a mesh of flat ribbons (two vertices a point, `points` a strand), built again
   * after a stroke; null once the mesh is no longer whole strands. */
  private strands(m: GpuMesh, points: number): GpuMesh['strand'] {
    const n = m.cpu.mask.length;
    if (points < 2 || n === 0 || n % (2 * points) !== 0 || m.cpu.indices.length !== (n / (2 * points)) * (points - 1) * 6) return null;
    if (m.strand && m.strand.points === points && m.strand.edits === m.edits) return m.strand;
    const p = m.cpu.positions;
    const center = new Float32Array(n * 3);
    const outward = new Float32Array(n * 3);
    const along = new Float32Array(n * 4);
    const mid = (v: number, c: number): number => (p[v * 3 + c] + p[v * 3 + 3 + c]) * 0.5;
    for (let first = 0; first < n; first += 2 * points) {
      for (let j = 0; j < points; j++) {
        const v = first + 2 * j;
        const a = first + 2 * Math.max(0, j - 1);
        const b = first + 2 * Math.min(points - 1, j + 1);
        let [tx, ty, tz] = [mid(b, 0) - mid(a, 0), mid(b, 1) - mid(a, 1), mid(b, 2) - mid(a, 2)];
        const tl = Math.hypot(tx, ty, tz);
        if (tl > 0) [tx, ty, tz] = [tx / tl, ty / tl, tz / tl];
        else [tx, ty, tz] = [0, 1, 0];
        const [sx, sy, sz] = [p[v * 3 + 3] - p[v * 3], p[v * 3 + 4] - p[v * 3 + 1], p[v * 3 + 5] - p[v * 3 + 2]];
        let [ox, oy, oz] = [sy * tz - sz * ty, sz * tx - sx * tz, sx * ty - sy * tx];
        const ol = Math.hypot(ox, oy, oz);
        if (ol > 0) [ox, oy, oz] = [ox / ol, oy / ol, oz / ol];
        else [ox, oy, oz] = [0, 0, 1];
        const half = Math.hypot(sx, sy, sz) * 0.5 || 1e-9;
        for (let k = 0; k < 2; k++) {
          const at = v + k;
          for (let c = 0; c < 3; c++) center[at * 3 + c] = mid(v, c);
          outward[at * 3] = ox;
          outward[at * 3 + 1] = oy;
          outward[at * 3 + 2] = oz;
          along[at * 4] = tx;
          along[at * 4 + 1] = ty;
          along[at * 4 + 2] = tz;
          along[at * 4 + 3] = k ? half : -half;
        }
      }
    }
    const gl = this.gl;
    const old = m.strand;
    const vao = old?.vao ?? gl.createVertexArray();
    const bufs = old?.bufs ?? [gl.createBuffer(), gl.createBuffer(), gl.createBuffer()];
    gl.bindVertexArray(vao);
    ([[0, 3, center], [1, 3, outward], [8, 4, along]] as const).forEach(([loc, size, data], i) => {
      gl.bindBuffer(gl.ARRAY_BUFFER, bufs[i]);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
      gl.enableVertexAttribArray(loc);
      gl.vertexAttribPointer(loc, size, gl.FLOAT, false, 0, 0);
    });
    gl.bindBuffer(gl.ARRAY_BUFFER, m.buffers[3]);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 1, gl.FLOAT, false, 0, 0);
    if (m.paintBuf) {
      gl.bindBuffer(gl.ARRAY_BUFFER, m.paintBuf);
      [[3, 3, 0], [4, 2, 12], [5, 2, 20]].forEach(([loc, size, off]) => {
        gl.enableVertexAttribArray(loc);
        gl.vertexAttribPointer(loc, size, gl.FLOAT, false, PF * 4, off);
      });
    }
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, m.buffers[2]);
    gl.bindVertexArray(null);
    m.strand = { vao, bufs, points, edits: m.edits };
    return m.strand;
  }

  private flat(id: number): boolean {
    return !(this.smoothOf.get(id) ?? this.smoothShading);
  }

  /** An object's subsurface, transmission and blend, as the engine stores them (null clears it to opaque). Returns
   * whether the drawing changes, so the caller redraws only then. */
  setMaterial(id: number, m: ObjectMaterial | null): boolean {
    const was = this.materials.get(id);
    if (m && (m.subsurface > 0 || m.transmission > 0 || m.blend !== 'opaque' || m.linear || m.strands)) {
      if (was && JSON.stringify(was) === JSON.stringify(m)) return false;
      this.materials.set(id, m);
      return true;
    }
    return this.materials.delete(id);
  }

  addMatcap(name: string, image: TexImageSource): void {
    const gl = this.gl;
    const old = this.matcaps.get(name);
    if (old) gl.deleteTexture(old);
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    this.matcaps.set(name, tex);
  }

  patch(update: VertexUpdate): boolean {
    const m = this.meshes.get(update.id);
    if (!m || update.indices.length === 0) return false;
    const { cpu } = m;
    let lo = Infinity;
    let hi = -1;
    for (let k = 0; k < update.indices.length; k++) {
      const v = update.indices[k];
      if (v >= cpu.mask.length) continue;
      cpu.positions.set(update.positions.subarray(k * 3, k * 3 + 3), v * 3);
      cpu.normals.set(update.normals.subarray(k * 3, k * 3 + 3), v * 3);
      cpu.mask[v] = update.mask[k];
      if (v < lo) lo = v;
      if (v > hi) hi = v;
    }
    if (hi < 0) return false;
    const gl = this.gl;
    let painted = false;
    if (update.paint) {
      if (!cpu.paint) {
        const n = cpu.mask.length;
        cpu.paint = new Float32Array(n * PF);
        for (let v = 0; v < n; v++) cpu.paint.set(PAINT_DEFAULT, v * PF);
        for (let k = 0; k < update.indices.length; k++) if (update.indices[k] < n) cpu.paint.set(update.paint.subarray(k * PF, k * PF + PF), update.indices[k] * PF);
        gl.bindVertexArray(m.vao);
        m.paintBuf = this.paintBuffer(cpu.paint);
        gl.bindVertexArray(null);
        m.buffers.push(m.paintBuf);
      } else {
        for (let k = 0; k < update.indices.length; k++) if (update.indices[k] < cpu.mask.length) cpu.paint.set(update.paint.subarray(k * PF, k * PF + PF), update.indices[k] * PF);
        painted = true;
      }
    }
    const d = m.dirty ?? (m.dirty = { verts: [], paint: false });
    d.verts.push(update.indices);
    d.paint ||= painted;
    m.revision = update.revision;
    m.edits++;
    return true;
  }

  /** Uploads what stroke updates changed since the last upload, once per mesh; render and topology deltas call it
   * first, so the GPU always draws, and a delta always lands on, every update that came before. */
  flush(only?: GpuMesh): void {
    const gl = this.gl;
    for (const m of only ? [only] : this.meshes.values()) {
      const d = m.dirty;
      if (!d) continue;
      m.dirty = null;
      const { cpu } = m;
      const all = new Uint32Array(d.verts.reduce((total, v) => total + v.length, 0));
      let at = 0;
      for (const v of d.verts) {
        all.set(v, at);
        at += v.length;
      }
      all.sort();
      const n = cpu.mask.length;
      const [pos, nrm, , msk] = m.buffers;
      for (const [lo, top] of runs(all, null)) {
        if (lo >= n) break;
        const hi = Math.min(top, n - 1);
        const c = hi - lo + 1;
        if (d.paint && cpu.paint && m.paintBuf) {
          gl.bindBuffer(gl.ARRAY_BUFFER, m.paintBuf);
          gl.bufferSubData(gl.ARRAY_BUFFER, lo * PF * 4, cpu.paint, lo * PF, c * PF);
        }
        gl.bindBuffer(gl.ARRAY_BUFFER, pos);
        gl.bufferSubData(gl.ARRAY_BUFFER, lo * 12, cpu.positions, lo * 3, c * 3);
        gl.bindBuffer(gl.ARRAY_BUFFER, nrm);
        gl.bufferSubData(gl.ARRAY_BUFFER, lo * 12, cpu.normals, lo * 3, c * 3);
        gl.bindBuffer(gl.ARRAY_BUFFER, msk);
        gl.bufferSubData(gl.ARRAY_BUFFER, lo * 4, cpu.mask, lo, c);
      }
      this.refreshExpanded(m, all);
    }
  }

  /** Applies a dynamic topology stroke's delta in place, uploading only the runs it touched; false when this mesh
   * cannot take one (hidden faces, the face group or UV checker copies, a delta that shrinks it), and the caller
   * fetches the whole mesh instead. */
  patchTopology(d: TopologyDelta): boolean {
    const m = this.meshes.get(d.id);
    if (!m || m.expanded || m.checker) return false;
    this.flush(m);
    const { cpu } = m;
    const oldV = cpu.mask.length;
    const oldT = cpu.indices.length / 3;
    const [nV, nT] = [d.vertexCount, d.triangleCount];
    if (m.drawn.length !== cpu.indices.length || nV < oldV || nT < oldT || !!d.paint !== !!cpu.paint) return false;
    const floats = (n: number): Float32Array => new Float32Array(n);
    cpu.positions = roomy(cpu.positions, nV * 3, floats);
    cpu.normals = roomy(cpu.normals, nV * 3, floats);
    cpu.mask = roomy(cpu.mask, nV, floats);
    if (cpu.paint) cpu.paint = roomy(cpu.paint, nV * PF, floats);
    for (let k = 0; k < d.indices.length; k++) {
      const v = d.indices[k];
      if (v >= nV) continue;
      cpu.positions.set(d.positions.subarray(k * 3, k * 3 + 3), v * 3);
      cpu.normals.set(d.normals.subarray(k * 3, k * 3 + 3), v * 3);
      cpu.mask[v] = d.mask[k];
      if (cpu.paint && d.paint) cpu.paint.set(d.paint.subarray(k * PF, k * PF + PF), v * PF);
      for (let c = 0; c < 3; c++) {
        const x = d.positions[k * 3 + c];
        if (x < m.lo[c]) m.lo[c] = x;
        if (x > m.hi[c]) m.hi[c] = x;
      }
    }
    const indices = roomy(m.drawn, nT * 3, (n) => new Uint32Array(n));
    for (let k = 0; k < d.triangles.length; k++) if (d.triangles[k] < nT) indices.set(d.corners.subarray(k * 3, k * 3 + 3), d.triangles[k] * 3);
    cpu.indices = indices;
    m.drawn = indices;
    m.cornersOf = null;
    m.count = indices.length;
    cpu.groups = null;
    m.drawnTris = roomy(m.drawnTris, nT, (n) => new Uint32Array(n));
    for (let t = oldT; t < nT; t++) m.drawnTris[t] = t;
    const gl = this.gl;
    const send = (target: number, buf: WebGLBuffer | null, data: Float32Array | Uint32Array, stride: number, grow: boolean, spans: [number, number][]): void => {
      gl.bindBuffer(target, buf);
      if (grow) {
        gl.bufferData(target, data.buffer.byteLength, gl.DYNAMIC_DRAW);
        gl.bufferSubData(target, 0, data);
        return;
      }
      for (const [a, b] of spans) gl.bufferSubData(target, a * stride * 4, data, a * stride, (b - a + 1) * stride);
    };
    const [pos, nrm, idx, msk] = m.buffers;
    const vgrow = nV > m.vroom;
    const vspans = vgrow ? [] : runs(d.indices, null);
    send(gl.ARRAY_BUFFER, pos, cpu.positions, 3, vgrow, vspans);
    send(gl.ARRAY_BUFFER, nrm, cpu.normals, 3, vgrow, vspans);
    send(gl.ARRAY_BUFFER, msk, cpu.mask, 1, vgrow, vspans);
    if (cpu.paint) send(gl.ARRAY_BUFFER, m.paintBuf, cpu.paint, PF, vgrow, vspans);
    if (vgrow) m.vroom = Math.floor(Math.min(cpu.positions.buffer.byteLength / 12, cpu.normals.buffer.byteLength / 12, cpu.mask.buffer.byteLength / 4, cpu.paint ? cpu.paint.buffer.byteLength / (PF * 4) : Infinity));
    const tgrow = nT > m.troom;
    gl.bindVertexArray(m.vao);
    send(gl.ELEMENT_ARRAY_BUFFER, idx, indices, 3, tgrow, tgrow ? [] : runs(d.triangles, null));
    gl.bindVertexArray(null);
    if (tgrow) m.troom = indices.buffer.byteLength / 12;
    if (m.lines) {
      gl.deleteBuffer(m.lines.buf);
      gl.deleteVertexArray(m.lines.vao);
      m.lines = null;
    }
    m.revision = d.revision;
    m.edits++;
    return true;
  }

  setRevision(id: number, revision: number): void {
    const m = this.meshes.get(id);
    if (m) m.revision = revision;
  }

  has(id: number, revision: number): boolean {
    return this.meshes.get(id)?.revision === revision;
  }

  ids(): number[] {
    return [...this.meshes.keys()];
  }

  remove(id: number): void {
    const m = this.meshes.get(id);
    if (!m) return;
    this.dropChecker(m);
    this.dropExpanded(m);
    if (this.reach?.mesh === m) this.dropReach();
    if (this.heat?.mesh === m) this.dropHeat();
    if (m.paintTexture) this.gl.deleteTexture(m.paintTexture);
    if (m.paintMr) this.gl.deleteTexture(m.paintMr);
    if (m.lines) {
      this.gl.deleteBuffer(m.lines.buf);
      this.gl.deleteVertexArray(m.lines.vao);
    }
    if (m.strand) {
      m.strand.bufs.forEach((b) => this.gl.deleteBuffer(b));
      this.gl.deleteVertexArray(m.strand.vao);
    }
    m.buffers.forEach((b) => this.gl.deleteBuffer(b));
    this.gl.deleteVertexArray(m.vao);
    this.meshes.delete(id);
  }

  /** After the browser gives a lost context back: the programs and every mesh are built again from the copies kept
   * here. Images handed in (matcaps, the environment, painted textures, the UV checker, the reference) are gone. */
  restore(): void {
    const gl = this.gl;
    this.meshProgram = compile(gl, MESH_VS, MESH_FS);
    this.bgProgram = compile(gl, BG_VS, BG_FS);
    this.gradientProgram = compile(gl, BG_VS, GRADIENT_FS);
    this.floorProgram = compile(gl, BG_VS, FLOOR_FS);
    this.bgVao = gl.createVertexArray();
    this.blankEnv = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.blankEnv);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([0, 0, 0, 255]));
    gl.enable(gl.DEPTH_TEST);
    this.blank = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.blank);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([128, 128, 128, 255]));
    this.lineProgram = null;
    this.strandDepth = null;
    this.strandProgram = null;
    this.shadow = null;
    this.shadowVP = null;
    this.shadowStamp = '';
    this.shadowProgram = null;
    this.groundProgram = null;
    this.groundVao = null;
    this.referenceProgram = null;
    this.referenceVao = null;
    this.reference = null;
    this.env = null;
    this.matcaps.clear();
    this.post = anyPost(this.postSettings) ? new PostFx(gl) : null;
    const held = [...this.meshes.values()];
    this.meshes.clear();
    for (const m of held) {
      const tris = m.cpu.indices.length / 3;
      let hidden: Uint8Array | null = null;
      if (m.drawnTris.length < tris) {
        hidden = new Uint8Array(tris).fill(1);
        for (let k = 0; k < m.drawnTris.length; k++) hidden[m.drawnTris[k]] = 0;
      }
      this.upload({ ...m.cpu, revision: m.revision, hidden });
    }
  }

  render(camera: OrbitCamera, width: number, height: number): void {
    const gl = this.gl;
    if (gl.isContextLost()) return;
    this.flush();
    const p = this.postSettings;
    const post = this.post && anyPost(p) ? this.post : null;
    // The key light: its world direction (from azimuth and elevation, about the view when it follows the camera).
    const L = this.lighting;
    const az = (L.keyAzimuth * Math.PI) / 180;
    const el = (L.keyElevation * Math.PI) / 180;
    const dir: [number, number, number] = [Math.cos(el) * Math.sin(az), Math.sin(el), Math.cos(el) * Math.cos(az)];
    const view = camera.view();
    // view is column-major: world to view rotates by its upper 3 by 3; its transpose takes view back to world.
    const toView = (d: [number, number, number]): [number, number, number] => [view[0] * d[0] + view[4] * d[1] + view[8] * d[2], view[1] * d[0] + view[5] * d[1] + view[9] * d[2], view[2] * d[0] + view[6] * d[1] + view[10] * d[2]];
    const toWorld = (d: [number, number, number]): [number, number, number] => [view[0] * d[0] + view[1] * d[1] + view[2] * d[2], view[4] * d[0] + view[5] * d[1] + view[6] * d[2], view[8] * d[0] + view[9] * d[1] + view[10] * d[2]];
    const keyView = L.keyFollowsView ? dir : toView(dir);
    const keyWorld = L.keyFollowsView ? toWorld(dir) : dir;
    // Subsurface reads thickness from the key light's depth map, so the map is drawn for it too.
    const subsurface = [...this.materials.entries()].some(([id, m]) => m.subsurface > 0 && this.meshes.has(id));
    // The map depends only on the light and the meshes, so a frame that moved neither (an orbit with the key light
    // fixed in the world, a gizmo hover, a panel change) reuses it instead of drawing every triangle again.
    let shadowMap: Float32Array | null = null;
    if ((L.shadows || L.ground || subsurface) && this.meshes.size > 0) {
      let stamp = keyWorld.join();
      for (const [id, m] of this.meshes) {
        const mat = this.materials.get(id);
        stamp += `|${id}:${m.serial}:${m.edits}:${mat?.blend ?? ''}:${mat?.opacity ?? ''}:${this.previews.get(id)?.join() ?? ''}`;
      }
      if (stamp !== this.shadowStamp || !this.shadowVP) {
        this.shadowVP = this.renderShadow(keyWorld);
        this.shadowStamp = stamp;
      }
      shadowMap = this.shadowVP;
    }
    const shadowVP = L.shadows ? shadowMap : null;
    if (post) post.begin(width, height);
    else gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, width, height);
    gl.clearColor(this.clear[0], this.clear[1], this.clear[2], 1);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    const vp = camera.viewProjection();
    const env = this.env && this.lighting.environment ? this.env : null;
    if (env && this.lighting.background) {
      // The environment behind the scene: a fullscreen triangle that looks up each pixel's view direction.
      const inv = invert(vp);
      if (inv) {
        // Drawn at the far plane, which the cleared depth equals, so the depth test is off for it.
        gl.disable(gl.DEPTH_TEST);
        gl.depthMask(false);
        gl.useProgram(this.bgProgram);
        gl.uniformMatrix4fv(gl.getUniformLocation(this.bgProgram, 'uInvViewProj'), false, inv);
        gl.uniform1f(gl.getUniformLocation(this.bgProgram, 'uEnvRot'), this.lighting.rotation);
        gl.uniform1f(gl.getUniformLocation(this.bgProgram, 'uExposure'), this.lighting.exposure);
        this.toneUniforms(this.bgProgram);
        gl.uniform1f(gl.getUniformLocation(this.bgProgram, 'uBlur'), this.lighting.blur * (env.levels - 1));
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, env.tex);
        gl.uniform1i(gl.getUniformLocation(this.bgProgram, 'uEnv'), 1);
        gl.bindVertexArray(this.bgVao);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.activeTexture(gl.TEXTURE0);
        gl.depthMask(true);
        gl.enable(gl.DEPTH_TEST);
      }
    } else if (this.backdrop.mode === 'gradient') {
      this.drawGradient(width, height);
    }
    if (this.backdrop.grid) this.drawFloor(camera, vp);
    // Additive objects are drawn last, adding their light over what is already drawn without writing depth (in X-ray
    // everything already blends, and they blend as the rest do).
    const additive = (id: number): boolean => this.materials.get(id)?.blend === 'additive';
    const order = [...this.meshes].sort(([a], [b]) => Number(additive(a)) - Number(additive(b)));
    const hairy = (id: number, m: GpuMesh): boolean => !this.xray && !additive(id) && !!this.materials.get(id)?.strands && !m.checker && !(this.showGroups && m.expanded);
    const strands = order.filter(([id, m]) => hairy(id, m));
    const glow = strands.length ? order.filter(([id]) => additive(id)) : [];
    const draws: [WebGLProgram, [number, GpuMesh][]][] = [[this.meshProgram, order.filter(([id, m]) => !hairy(id, m) && !(glow.length && additive(id)))]];
    if (strands.length) draws.push([this.strandProgram ??= compile(gl, MESH_VS, STRAND_FS), strands]);
    if (glow.length) draws.push([this.meshProgram, glow]);
    const frame: Frame = { camera, height, view, vp, toView, keyView, env, shadowMap, shadowVP, post: post !== null, objects: [] };
    for (const [program, objects] of draws) this.drawMeshes(program, { ...frame, objects });
    // What is drawn over the meshes (wire, ground shadow, reference) keeps their reflectivity in alpha as it is.
    const keepAlpha = post !== null && p.ssr;
    if (keepAlpha) gl.colorMask(true, true, true, false);
    if (this.wireframe) this.drawWire(vp);
    gl.bindVertexArray(null);
    if (shadowMap && L.ground && this.shadow && this.groundBox) this.drawGround(vp, shadowMap);
    if (this.reference && this.referencePlace) this.drawReference(vp);
    if (keepAlpha) gl.colorMask(true, true, true, true);
    if (post) {
      const proj = camera.projection();
      const inv = invert(proj);
      if (inv) post.finish(p, proj, inv, camera.distance * 0.1, camera.distance);
    }
  }

  /** Draws some of a frame's objects with the lit mesh program, or with its strand build (hair, brows, lashes). */
  private drawMeshes(program: WebGLProgram, { camera, height, view, vp, toView, keyView, env, shadowMap, shadowVP, post, objects }: Frame): void {
    const gl = this.gl;
    const L = this.lighting;
    const p = this.postSettings;
    this.program = program;
    gl.useProgram(this.program);
    gl.uniform1f(gl.getUniformLocation(this.program,'uChecker'), 0);
    gl.uniformMatrix4fv(gl.getUniformLocation(this.program,'uViewProj'), false, vp);
    gl.uniformMatrix4fv(gl.getUniformLocation(this.program,'uView'), false, camera.view());
    gl.uniform1f(gl.getUniformLocation(this.program,'uOrtho'), camera.orthographic ? 1 : 0);
    const base = gl.getUniformLocation(this.program,'uBase');
    const painted = gl.getUniformLocation(this.program,'uPainted');
    const checker = gl.getUniformLocation(this.program,'uChecker');
    const lit = gl.getUniformLocation(this.program,'uLit');
    const cap = gl.getUniformLocation(this.program,'uCap');
    const tint = gl.getUniformLocation(this.program,'uTint');
    const image = gl.getUniformLocation(this.program,'uImage');
    gl.uniform1i(gl.getUniformLocation(this.program,'uMatcap'), 0);
    gl.uniform1f(gl.getUniformLocation(this.program,'uEnvOn'), env ? 1 : 0);
    gl.uniform1f(gl.getUniformLocation(this.program,'uEnvRot'), this.lighting.rotation);
    gl.uniform1f(gl.getUniformLocation(this.program,'uEnvMaxLod'), env ? env.levels - 1 : 0);
    gl.uniform1f(gl.getUniformLocation(this.program,'uExposure'), this.lighting.exposure);
    gl.uniform1f(gl.getUniformLocation(this.program,'uLightScale'), env ? this.lighting.lights : 1);
    this.toneUniforms(this.program);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, env ? env.tex : this.blankEnv);
    gl.uniform1i(gl.getUniformLocation(this.program,'uEnv'), 1);
    const k = L.keyIntensity;
    gl.uniform3f(gl.getUniformLocation(this.program,'uKeyDir'), ...keyView);
    gl.uniform3f(gl.getUniformLocation(this.program,'uKeyColor'), 2.6 * k * L.keyColor[0], 2.6 * k * L.keyColor[1], 2.6 * k * L.keyColor[2]);
    gl.uniform1f(gl.getUniformLocation(this.program,'uShadowOn'), shadowVP ? 1 : 0);
    gl.uniform1f(gl.getUniformLocation(this.program,'uDepthOn'), shadowMap ? 1 : 0);
    gl.uniform1f(gl.getUniformLocation(this.program,'uShadowRange'), this.shadowRange);
    if (shadowMap && !shadowVP) gl.uniformMatrix4fv(gl.getUniformLocation(this.program,'uShadowVP'), false, shadowMap);
    gl.uniform1f(gl.getUniformLocation(this.program,'uShadowBias'), 0.003);
    const extra = L.extra.slice(0, 3);
    const dirs = new Float32Array(9);
    const cols = new Float32Array(9);
    const spots = new Float32Array(12);
    const aims = new Float32Array(9);
    const box = extra.some((x) => x.kind === 'spot') ? this.sceneBox() : null;
    extra.forEach((x, i) => {
      const a = (x.azimuth * Math.PI) / 180;
      const e = (x.elevation * Math.PI) / 180;
      const d: [number, number, number] = [Math.cos(e) * Math.sin(a), Math.sin(e), Math.cos(e) * Math.cos(a)];
      const dView = x.followsView ? d : toView(d);
      cols.set([2.6 * x.intensity * x.color[0], 2.6 * x.intensity * x.color[1], 2.6 * x.intensity * x.color[2]], i * 3);
      if (x.kind === 'spot' && box) {
        // In view space: the scene's centre, the spot out along its direction from there, aiming back at the centre.
        const c = box.center;
        const cv: [number, number, number] = [view[0] * c[0] + view[4] * c[1] + view[8] * c[2] + view[12], view[1] * c[0] + view[5] * c[1] + view[9] * c[2] + view[13], view[2] * c[0] + view[6] * c[1] + view[10] * c[2] + view[14]];
        const reach = Math.max(0.1, x.distance ?? 3) * box.radius;
        dirs.set([cv[0] + dView[0] * reach, cv[1] + dView[1] * reach, cv[2] + dView[2] * reach], i * 3);
        aims.set([-dView[0], -dView[1], -dView[2]], i * 3);
        const half = ((Math.min(179, Math.max(1, x.cone ?? 45)) / 2) * Math.PI) / 180;
        const outer = Math.cos(half);
        const inner = Math.max(outer + 1e-4, Math.cos(half * (1 - Math.min(1, Math.max(0, x.softness ?? 0.25)))));
        spots.set([1, outer, inner, reach], i * 4);
      } else dirs.set(dView, i * 3);
    });
    gl.uniform1i(gl.getUniformLocation(this.program,'uExtraCount'), extra.length);
    gl.uniform3fv(gl.getUniformLocation(this.program,'uExtraDir'), dirs);
    gl.uniform3fv(gl.getUniformLocation(this.program,'uExtraColor'), cols);
    gl.uniform4fv(gl.getUniformLocation(this.program,'uExtraSpot'), spots);
    gl.uniform3fv(gl.getUniformLocation(this.program,'uExtraAim'), aims);
    if (shadowVP) gl.uniformMatrix4fv(gl.getUniformLocation(this.program,'uShadowVP'), false, shadowVP);
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D, shadowMap && this.shadow ? this.shadow.tex : this.blankEnv);
    gl.uniform1i(gl.getUniformLocation(this.program,'uShadowMap'), 2);
    gl.activeTexture(gl.TEXTURE0);
    const model = gl.getUniformLocation(this.program,'uModel');
    const sss = gl.getUniformLocation(this.program,'uSss');
    const sssColor = gl.getUniformLocation(this.program,'uSssColor');
    const sssRadius = gl.getUniformLocation(this.program,'uSssRadius');
    const trans = gl.getUniformLocation(this.program,'uTrans');
    const ior = gl.getUniformLocation(this.program,'uIor');
    // X-ray: every object drawn see-through without writing depth, so what is behind and inside shows.
    gl.uniform1f(gl.getUniformLocation(this.program,'uAlpha'), this.xray ? 0.42 : 1);
    gl.uniform1f(gl.getUniformLocation(this.program,'uReflectOut'), post && p.ssr && !this.xray ? 1 : 0);
    const dim = gl.getUniformLocation(this.program,'uDim');
    if (this.xray) {
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
      gl.depthMask(false);
    }
    const blendAt = gl.getUniformLocation(this.program,'uBlend');
    const opacityAt = gl.getUniformLocation(this.program,'uOpacity');
    const flatAt = gl.getUniformLocation(this.program,'uFlat');
    const guideAt = gl.getUniformLocation(this.program,'uGuide');
    const g = this.guides;
    if (g) {
      const u = (name: string): WebGLUniformLocation | null => gl.getUniformLocation(this.program,name);
      gl.uniform1f(u('uGuideOn'), g.point ? 1 : 0);
      gl.uniform3f(u('uGuidePoint'), ...(g.point ?? g.center));
      gl.uniform1f(u('uGuideRadius'), Math.max(1e-6, g.radius));
      gl.uniform1f(u('uGuideRing'), g.ring ? 1 : 0);
      gl.uniform1f(u('uGuideCopies'), g.copies ? 1 : 0);
      gl.uniform1f(u('uGuideReach'), g.reach ? 1 : 0);
      gl.uniform1fv(u('uGuideFall'), new Float32Array(Array.from({ length: 17 }, (_, i) => g.fall[i] ?? 0)));
      gl.uniform3f(u('uGuideColor'), ...g.color);
      gl.uniform3f(u('uMirror'), g.mirror[0] ? 1 : 0, g.mirror[1] ? 1 : 0, g.mirror[2] ? 1 : 0);
      gl.uniform1f(u('uMirrorLines'), g.lines ? 1 : 0);
      gl.uniform1i(u('uRadial'), Math.max(1, Math.min(150, Math.round(g.radial))));
      gl.uniform3f(u('uSymCenter'), ...g.center);
    }
    const reachAttr = gl.getUniformLocation(this.program,'uReachAttr');
    // A mesh that grew since (dynamic topology) would read past the weights, and WebGL refuses such a draw.
    if (this.reach && this.reach.cpu.length < this.reach.mesh.vroom) this.dropReach();
    if (this.heat && this.heat.count < this.heat.mesh.vroom) this.dropHeat();
    const heatAt = gl.getUniformLocation(this.program,'uHeatOn');
    const linearAt = gl.getUniformLocation(this.program,'uLinear');
    const strandAt = gl.getUniformLocation(this.program,'uStrand');
    const coverAt = gl.getUniformLocation(this.program,'uCoverOut');
    gl.uniform1f(strandAt, 0);
    // One pixel's size at distance 1, or anywhere in a parallel view, from the projection's vertical scale.
    const pixel = 2 / (Math.max(1, height) * camera.projection()[5]);
    let adding = false;
    for (const [id, m] of objects) {
      gl.uniformMatrix4fv(model, false, this.previews.get(id) ?? IDENTITY);
      gl.uniform1f(guideAt, g && id === this.active ? 1 : 0);
      gl.uniform1f(reachAttr, this.reach?.mesh === m && this.reach.on ? 1 : 0);
      gl.uniform1f(heatAt, this.heat?.mesh === m ? 1 : 0);
      const mat = this.materials.get(id);
      if (!adding && !this.xray && mat?.blend === 'additive') {
        adding = true;
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.ONE, gl.ONE);
        gl.depthMask(false);
      }
      gl.uniform1f(blendAt, mat?.blend === 'dithered' ? 1 : mat?.blend === 'additive' ? 2 : 0);
      gl.uniform1f(opacityAt, mat?.opacity ?? 1);
      gl.uniform1f(flatAt, this.flat(id) ? 1 : 0);
      gl.uniform1f(linearAt, mat?.linear ? 1 : 0);
      gl.uniform1f(sss, mat?.subsurface ?? 0);
      gl.uniform3f(sssColor, ...(mat?.subsurfaceColor ?? [1, 0.35, 0.25]));
      gl.uniform1f(sssRadius, mat?.subsurfaceRadius ?? 0.2);
      gl.uniform1f(trans, mat?.transmission ?? 0);
      gl.uniform1f(ior, mat?.ior ?? 1.45);
      const name = this.shadingOf(id);
      const tex = this.matcaps.get(name);
      const s = SHADINGS[name] ?? SHADINGS.clay;
      gl.uniform1f(lit, tex ? 0 : s.lit ? 1 : 0);
      gl.uniform4f(cap, ...s.cap);
      gl.uniform3f(tint, ...s.tint);
      gl.uniform1f(image, tex ? 1 : 0);
      gl.bindTexture(gl.TEXTURE_2D, tex ?? this.blank);
      if (id === this.active || this.oneClay) gl.uniform3f(base, 0.86, 0.74, 0.66);
      else gl.uniform3f(base, 0.72, 0.7, 0.68);
      // Darken others: only with an active object to stand out, and never the Live boolean's result (id 0).
      gl.uniform1f(dim, this.active !== null && id !== this.active && id !== 0 ? 1 - this.dimOthers : 1);
      if (m.checker) {
        gl.uniform1f(painted, 1);
        // 2 samples the painted texture on unit 3 at the corner UVs; 1 draws the checker.
        gl.uniform1f(checker, m.paintTexture ? 2 : 1);
        if (m.paintTexture) {
          gl.activeTexture(gl.TEXTURE3);
          gl.bindTexture(gl.TEXTURE_2D, m.paintTexture);
          gl.uniform1i(gl.getUniformLocation(this.program,'uPaintTex'), 3);
          if (m.paintMr) {
            gl.activeTexture(gl.TEXTURE4);
            gl.bindTexture(gl.TEXTURE_2D, m.paintMr);
            gl.uniform1i(gl.getUniformLocation(this.program,'uPaintMr'), 4);
          }
          gl.activeTexture(gl.TEXTURE0);
        }
        gl.uniform1f(gl.getUniformLocation(this.program,'uPaintMrOn'), m.paintTexture && m.paintMr ? 1 : 0);
        gl.bindVertexArray(m.checker.vao);
        gl.vertexAttrib2f(4, PAINT_DEFAULT[3], PAINT_DEFAULT[4]);
        gl.vertexAttrib2f(5, 1, 0);
        gl.drawArrays(gl.TRIANGLES, 0, m.checker.corners);
        gl.uniform1f(checker, 0);
        continue;
      }
      if (this.showGroups && m.expanded) {
        gl.uniform1f(painted, 1);
        gl.bindVertexArray(m.expanded.vao);
        gl.vertexAttrib2f(4, PAINT_DEFAULT[3], PAINT_DEFAULT[4]);
        gl.vertexAttrib2f(5, 1, 0);
        gl.drawArrays(gl.TRIANGLES, 0, m.expanded.corners);
        continue;
      }
      gl.uniform1f(painted, m.paintBuf ? 1 : 0);
      const strand = mat?.strands ? this.strands(m, mat.strands) : null;
      if (strand) {
        const cover = !post && !this.xray && this.samples;
        gl.uniform1f(strandAt, pixel);
        gl.uniform1f(coverAt, cover ? 1 : 0);
        if (cover) gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
        gl.bindVertexArray(strand.vao);
        const first = program !== this.meshProgram;
        if (first) {
          this.strandDepth ??= compile(gl, MESH_VS, STRAND_DEPTH_FS);
          const d = this.strandDepth;
          const u = (name: string): WebGLUniformLocation | null => gl.getUniformLocation(d, name);
          gl.useProgram(d);
          gl.uniformMatrix4fv(u('uViewProj'), false, vp);
          gl.uniformMatrix4fv(u('uView'), false, view);
          gl.uniformMatrix4fv(u('uModel'), false, this.previews.get(id) ?? IDENTITY);
          gl.uniform1f(u('uOrtho'), camera.orthographic ? 1 : 0);
          gl.uniform1f(u('uStrand'), pixel);
          gl.uniform1f(u('uCoverOut'), cover ? 1 : 0);
          gl.uniform1f(u('uPainted'), m.paintBuf ? 1 : 0);
          gl.uniform1f(u('uBlend'), mat?.blend === 'dithered' ? 1 : 0);
          gl.uniform1f(u('uOpacity'), mat?.opacity ?? 1);
          gl.colorMask(false, false, false, false);
          gl.drawElements(gl.TRIANGLES, m.count, gl.UNSIGNED_INT, 0);
          gl.colorMask(true, true, true, true);
          gl.useProgram(program);
          gl.depthFunc(gl.EQUAL);
          gl.depthMask(false);
        }
        gl.drawElements(gl.TRIANGLES, m.count, gl.UNSIGNED_INT, 0);
        if (first) {
          gl.depthFunc(gl.LESS);
          gl.depthMask(true);
        }
        if (cover) gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
        gl.uniform1f(strandAt, 0);
        continue;
      }
      gl.bindVertexArray(m.vao);
      if (!m.paintBuf) {
        gl.vertexAttrib3f(3, PAINT_DEFAULT[0], PAINT_DEFAULT[1], PAINT_DEFAULT[2]);
        gl.vertexAttrib2f(4, PAINT_DEFAULT[3], PAINT_DEFAULT[4]);
        gl.vertexAttrib2f(5, 1, 0);
      }
      gl.drawElements(gl.TRIANGLES, m.count, gl.UNSIGNED_INT, 0);
    }
    if (this.xray || adding) {
      gl.depthMask(true);
      gl.disable(gl.BLEND);
    }
  }

  /** Every mesh's bounds as a centre and a radius (half the diagonal), where spot lights are placed about. */
  private sceneBox(): { center: [number, number, number]; radius: number } {
    const lo = [Infinity, Infinity, Infinity];
    const hi = [-Infinity, -Infinity, -Infinity];
    for (const m of this.meshes.values()) for (let c = 0; c < 3; c++) {
      lo[c] = Math.min(lo[c], m.lo[c]);
      hi[c] = Math.max(hi[c], m.hi[c]);
    }
    if (!(lo[0] <= hi[0])) return { center: [0, 0, 0], radius: 1 };
    return { center: [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2], radius: Math.max(1e-3, Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) / 2) };
  }

  /** The tone map and grade's uniforms (TONE_GLSL) on a program in use. */
  private toneUniforms(p: WebGLProgram | null): void {
    if (!p) return;
    const gl = this.gl;
    const L = this.lighting;
    gl.uniform1f(gl.getUniformLocation(p, 'uTone'), Math.max(0, TONES.indexOf(L.tone)));
    gl.uniform1f(gl.getUniformLocation(p, 'uContrast'), L.contrast);
    gl.uniform1f(gl.getUniformLocation(p, 'uSaturation'), L.saturation);
    gl.uniform1f(gl.getUniformLocation(p, 'uTemperature'), L.temperature);
  }

  private wireframe = false;
  private wireActiveOnly = false;
  private dimOthers = 0;
  private xray = false;
  private lineProgram: WebGLProgram | null = null;
  private strandDepth: WebGLProgram | null = null;
  private strandProgram: WebGLProgram | null = null;
  /** The mesh program the draws in hand set their uniforms on. */
  private program: WebGLProgram;
  /** Whether the canvas has more than one sample a pixel; without, thin strands are dithered. */
  private samples: boolean;

  /** Draws every object's edges over it (a quad mesh's quad edges, else its triangle edges). */
  setWireframe(on: boolean): void {
    this.wireframe = on;
  }

  /** Limits the wireframe to the active object (the target being worked on) instead of every object. */
  setWireActiveOnly(on: boolean): void {
    this.wireActiveOnly = on;
  }

  /** Darkens the objects that are not active by this share (0 to 0.9), so the active one stands out. */
  setDimOthers(share: number): void {
    this.dimOthers = Math.max(0, Math.min(0.9, share));
  }

  private guides: Guides | null = null;

  /** Draws the brush and symmetry guides on the active object, or none. */
  setGuides(g: Guides | null): void {
    this.guides = g;
  }

  /** The engine's per-vertex reach weights for one mesh (location 6), kept on the CPU too so a new preview rewrites
   * only the span of vertices that changed. */
  private reach: { mesh: GpuMesh; buf: WebGLBuffer; cpu: Float32Array; set: Uint32Array; on: boolean } | null = null;

  /** Shows the weights the engine says one dab would give (vertex ids and weights), or with null none. A mesh drawn
   * through its corner copies (face groups, the UV checker) falls back to the shader's falloff reach. */
  setReach(id: number, vertices: ArrayLike<number> | null, weights: ArrayLike<number> | null): void {
    const gl = this.gl;
    const m = this.meshes.get(id);
    if (this.reach && (this.reach.mesh !== m || this.reach.cpu.length < this.reach.mesh.vroom)) this.dropReach();
    let r = this.reach;
    if (r && !vertices) r.on = false;
    if (!m || !vertices || !weights) return;
    if (!r) {
      const buf = gl.createBuffer();
      const cpu = new Float32Array(m.vroom);
      gl.bindBuffer(gl.ARRAY_BUFFER, buf);
      gl.bufferData(gl.ARRAY_BUFFER, cpu, gl.DYNAMIC_DRAW);
      gl.bindVertexArray(m.vao);
      gl.enableVertexAttribArray(6);
      gl.vertexAttribPointer(6, 1, gl.FLOAT, false, 0, 0);
      gl.bindVertexArray(null);
      r = this.reach = { mesh: m, buf, cpu, set: new Uint32Array(0), on: false };
    }
    let lo = Infinity;
    let hi = -1;
    for (const v of r.set) {
      r.cpu[v] = 0;
      if (v < lo) lo = v;
      if (v > hi) hi = v;
    }
    const set = new Uint32Array(vertices.length);
    for (let i = 0; i < vertices.length; i++) {
      const v = vertices[i];
      if (v >= r.cpu.length) continue;
      r.cpu[v] = weights[i] ?? 0;
      set[i] = v;
      if (v < lo) lo = v;
      if (v > hi) hi = v;
    }
    r.set = set;
    r.on = true;
    if (hi >= lo) {
      gl.bindBuffer(gl.ARRAY_BUFFER, r.buf);
      gl.bufferSubData(gl.ARRAY_BUFFER, lo * 4, r.cpu, lo, hi - lo + 1);
    }
  }

  /** Detaches the reach weights from their mesh's vertex array (it then reads the constant 0) and frees them. */
  private dropReach(): void {
    const r = this.reach;
    if (!r) return;
    const gl = this.gl;
    gl.bindVertexArray(r.mesh.vao);
    gl.disableVertexAttribArray(6);
    gl.bindVertexArray(null);
    gl.deleteBuffer(r.buf);
    this.reach = null;
  }

  /** One joint's weight on every vertex of one mesh (location 7) for the weight heat view, or none. */
  private heat: { mesh: GpuMesh; buf: WebGLBuffer; count: number } | null = null;

  /** Shows weights (one per vertex, 0 to 1) as the heat view on one object, or with null none. The buffer is kept
   * and rewritten in place while the object and its vertex room stay the same. */
  setHeat(id: number, weights: Float32Array | null): void {
    const gl = this.gl;
    const m = this.meshes.get(id);
    if (this.heat && (!weights || this.heat.mesh !== m || this.heat.count < (m?.vroom ?? 0))) this.dropHeat();
    if (!m || !weights) return;
    const data = new Float32Array(m.vroom);
    data.set(weights.subarray(0, Math.min(weights.length, m.vroom)));
    if (!this.heat) {
      const buf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, buf);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
      gl.bindVertexArray(m.vao);
      gl.enableVertexAttribArray(7);
      gl.vertexAttribPointer(7, 1, gl.FLOAT, false, 0, 0);
      gl.bindVertexArray(null);
      this.heat = { mesh: m, buf, count: m.vroom };
      return;
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, this.heat.buf);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, data);
  }

  private dropHeat(): void {
    const h = this.heat;
    if (!h) return;
    const gl = this.gl;
    gl.bindVertexArray(h.mesh.vao);
    gl.disableVertexAttribArray(7);
    gl.bindVertexArray(null);
    gl.deleteBuffer(h.buf);
    this.heat = null;
  }

  /** Draws every object see-through. */
  setXray(on: boolean): void {
    this.xray = on;
  }

  /** The mesh's edges as a line index buffer over its own positions. When every pair of triangles is a quad's two
   * halves (a, b, c, then a, c, d), the shared diagonal is left out so the wire shows quads. */
  private ensureLines(m: GpuMesh): NonNullable<GpuMesh['lines']> {
    if (m.lines) return m.lines;
    const gl = this.gl;
    const t = m.drawn;
    let quads = t.length % 6 === 0 && t.length > 0;
    for (let i = 0; quads && i < t.length; i += 6) quads = t[i + 3] === t[i] && t[i + 4] === t[i + 2];
    const seen = new Set<number>();
    const n = m.cpu.positions.length / 3;
    const out: number[] = [];
    const edge = (a: number, b: number): void => {
      const key = Math.min(a, b) * n + Math.max(a, b);
      if (seen.has(key)) return;
      seen.add(key);
      out.push(a, b);
    };
    if (quads) {
      for (let i = 0; i < t.length; i += 6) {
        const [a, b, c, d] = [t[i], t[i + 1], t[i + 2], t[i + 5]];
        edge(a, b);
        edge(b, c);
        edge(c, d);
        edge(d, a);
      }
    } else {
      for (let i = 0; i < t.length; i += 3) {
        edge(t[i], t[i + 1]);
        edge(t[i + 1], t[i + 2]);
        edge(t[i + 2], t[i]);
      }
    }
    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, m.buffers[0]);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 0, 0);
    const buf = gl.createBuffer();
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, buf);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint32Array(out), gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    m.lines = { vao, buf, count: out.length };
    return m.lines;
  }

  /** The wire, drawn after the surfaces and pulled a little toward the camera so the surface under it never hides it. */
  private drawWire(vp: Float32Array): void {
    const gl = this.gl;
    if (!this.lineProgram) this.lineProgram = compile(gl, LINE_VS, LINE_FS);
    gl.useProgram(this.lineProgram);
    gl.uniformMatrix4fv(gl.getUniformLocation(this.lineProgram, 'uViewProj'), false, vp);
    const model = gl.getUniformLocation(this.lineProgram, 'uModel');
    const color = gl.getUniformLocation(this.lineProgram, 'uColor');
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    for (const [id, m] of this.meshes) {
      if (this.wireActiveOnly && id !== this.active) continue;
      const lines = this.ensureLines(m);
      gl.uniformMatrix4fv(model, false, this.previews.get(id) ?? IDENTITY);
      gl.uniform4f(color, 0.08, 0.09, 0.11, id === this.active ? 0.55 : 0.35);
      gl.bindVertexArray(lines.vao);
      gl.drawElements(gl.LINES, lines.count, gl.UNSIGNED_INT, 0);
    }
    gl.disable(gl.BLEND);
    gl.useProgram(this.meshProgram);
  }

  private post: PostFx | null = null;
  private shadowRange = 1;
  private postSettings: PostSettings = { ...NO_POST };
  private shadow: { fb: WebGLFramebuffer; tex: WebGLTexture; size: number } | null = null;
  /** What the shadow map was last drawn from, and its light view-projection. */
  private shadowStamp = '';
  private shadowVP: Float32Array | null = null;
  private uploads = 0;
  private shadowProgram: WebGLProgram | null = null;
  private reference: { tex: WebGLTexture; aspect: number } | null = null;
  private referencePlace: string | null = null;
  private referenceOpacity = 0.45;
  private referenceProgram: WebGLProgram | null = null;
  private referenceVao: WebGLVertexArrayObject | null = null;

  /** The image for the reference plane (null removes it). */
  setReferenceImage(image: TexImageSource | null): void {
    const gl = this.gl;
    if (this.reference) gl.deleteTexture(this.reference.tex);
    this.reference = null;
    if (!image) return;
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    const size = image as { width: number; height: number };
    this.reference = { tex, aspect: size.width / Math.max(1, size.height) };
  }

  /** Places the reference image on a plane behind the scene: front, side or top (null: not in the scene). */
  setReferencePlane(place: string | null, opacity: number): void {
    this.referencePlace = place;
    this.referenceOpacity = opacity;
  }

  /** The image plane: a textured quad just behind the scene's bounds, facing the matching view, sized to the scene. */
  private drawReference(vp: Float32Array): void {
    const gl = this.gl;
    const ref = this.reference;
    if (!ref) return;
    if (!this.referenceProgram) {
      this.referenceProgram = compile(gl, REFERENCE_VS, REFERENCE_FS);
      this.referenceVao = gl.createVertexArray();
    }
    const lo = [Infinity, Infinity, Infinity];
    const hi = [-Infinity, -Infinity, -Infinity];
    for (const m of this.meshes.values()) for (let c = 0; c < 3; c++) {
      lo[c] = Math.min(lo[c], m.lo[c]);
      hi[c] = Math.max(hi[c], m.hi[c]);
    }
    if (!Number.isFinite(lo[0])) lo.splice(0, 3, -1, -1, -1), hi.splice(0, 3, 1, 1, 1);
    const center = [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2];
    const half = Math.max(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) * 0.65;
    const gap = half * 0.15;
    // Origin, then the half-axes along the image's width and height.
    const [o, u, v] =
      this.referencePlace === 'side'
        ? [[lo[0] - gap, center[1], center[2]], [0, 0, -half * ref.aspect], [0, half, 0]]
        : this.referencePlace === 'top'
          ? [[center[0], lo[1] - gap, center[2]], [half * ref.aspect, 0, 0], [0, 0, -half]]
          : [[center[0], center[1], lo[2] - gap], [half * ref.aspect, 0, 0], [0, half, 0]];
    const prog = this.referenceProgram;
    gl.useProgram(prog);
    gl.uniformMatrix4fv(gl.getUniformLocation(prog, 'uViewProj'), false, vp);
    gl.uniform3fv(gl.getUniformLocation(prog, 'uOrigin'), o);
    gl.uniform3fv(gl.getUniformLocation(prog, 'uAxisU'), u);
    gl.uniform3fv(gl.getUniformLocation(prog, 'uAxisV'), v);
    gl.uniform1f(gl.getUniformLocation(prog, 'uOpacity'), this.referenceOpacity);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, ref.tex);
    gl.uniform1i(gl.getUniformLocation(prog, 'uImage'), 0);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    gl.bindVertexArray(this.referenceVao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }

  private groundProgram: WebGLProgram | null = null;
  private groundVao: WebGLVertexArrayObject | null = null;
  private groundBox: { y: number; center: [number, number, number]; r: number } | null = null;

  /** The shadow catcher: a floor quad just under the scene, drawn as shadow only (blended, no colour of its own). */
  private drawGround(vp: Float32Array, shadowVP: Float32Array): void {
    const gl = this.gl;
    const g = this.groundBox;
    if (!g || !this.shadow) return;
    if (!this.groundProgram) {
      this.groundProgram = compile(gl, GROUND_VS, GROUND_FS);
      this.groundVao = gl.createVertexArray();
    }
    const prog = this.groundProgram;
    gl.useProgram(prog);
    gl.uniformMatrix4fv(gl.getUniformLocation(prog, 'uViewProj'), false, vp);
    gl.uniformMatrix4fv(gl.getUniformLocation(prog, 'uShadowVP'), false, shadowVP);
    gl.uniform3f(gl.getUniformLocation(prog, 'uCenter'), g.center[0], g.y - g.r * 0.002, g.center[2]);
    gl.uniform1f(gl.getUniformLocation(prog, 'uHalf'), g.r * 0.9);
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_2D, this.shadow.tex);
    gl.uniform1i(gl.getUniformLocation(prog, 'uShadowMap'), 2);
    gl.activeTexture(gl.TEXTURE0);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    gl.bindVertexArray(this.groundVao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }

  /** Draws every mesh's depth from the key light into a 2048 square map; returns the light's view-projection. */
  private renderShadow(keyWorld: [number, number, number]): Float32Array | null {
    const gl = this.gl;
    const size = 2048;
    if (!this.shadow) {
      const tex = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.DEPTH_COMPONENT24, size, size, 0, gl.DEPTH_COMPONENT, gl.UNSIGNED_INT, null);
      for (const p of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, p, gl.NEAREST);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      const fb = gl.createFramebuffer();
      gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, tex, 0);
      this.shadow = { fb, tex, size };
      this.shadowProgram = compile(gl, SHADOW_VS, SHADOW_FS);
    }
    // Fit an orthographic light camera around every mesh's bounds.
    const lo = [Infinity, Infinity, Infinity];
    const hi = [-Infinity, -Infinity, -Infinity];
    for (const m of this.meshes.values()) for (let c = 0; c < 3; c++) {
      lo[c] = Math.min(lo[c], m.lo[c]);
      hi[c] = Math.max(hi[c], m.hi[c]);
    }
    const center: [number, number, number] = [(lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2, (lo[2] + hi[2]) / 2];
    // The radius covers the ground shadow's floor too (twice the scene's footprint), so its shadow is not cut off.
    const r = Math.max(1e-3, Math.hypot(hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]) * 1.1);
    this.groundBox = { y: lo[1], center, r };
    const eye: [number, number, number] = [center[0] + keyWorld[0] * r * 2, center[1] + keyWorld[1] * r * 2, center[2] + keyWorld[2] * r * 2];
    const up: [number, number, number] = Math.abs(keyWorld[1]) > 0.99 ? [0, 0, 1] : [0, 1, 0];
    const vp = multiply(ortho(r, 1, r * 0.5, r * 3.5), lookAt(eye, center, up));
    // The orthographic depth is linear over 3r, which turns a depth difference into a thickness in world units.
    this.shadowRange = r * 3;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.shadow.fb);
    gl.viewport(0, 0, size, size);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    const prog = this.shadowProgram as WebGLProgram;
    gl.useProgram(prog);
    gl.uniformMatrix4fv(gl.getUniformLocation(prog, 'uLightVP'), false, vp);
    const model = gl.getUniformLocation(prog, 'uModel');
    const opacity = gl.getUniformLocation(prog, 'uOpacity');
    for (const [id, m] of this.meshes) {
      // Additive objects hide nothing, so they cast no shadow; dithered ones cast a share of one.
      const mat = this.materials.get(id);
      if (mat?.blend === 'additive') continue;
      gl.uniform1f(opacity, mat?.blend === 'dithered' ? mat.opacity : 1);
      gl.uniformMatrix4fv(model, false, this.previews.get(id) ?? IDENTITY);
      gl.bindVertexArray(m.vao);
      gl.drawElements(gl.TRIANGLES, m.count, gl.UNSIGNED_INT, 0);
    }
    gl.bindVertexArray(null);
    return vp;
  }

  /** Turns post effects on or off; the offscreen pipeline is built on first use. */
  setPost(settings: PostSettings): void {
    this.postSettings = { ...settings };
    if (!this.post && anyPost(settings)) this.post = new PostFx(this.gl);
  }

  private env: { tex: WebGLTexture; levels: number } | null = null;
  lighting: Lighting = { environment: false, background: false, rotation: 0, exposure: 1, lights: 0.35, tone: 'reinhard', contrast: 1, saturation: 1, temperature: 0, blur: 0.35, keyAzimuth: -36.9, keyElevation: 40.9, keyIntensity: 1, keyColor: [1, 0.94, 0.87], keyFollowsView: true, shadows: false, ground: false, extra: [] };

  /** Uploads an environment as a float texture with its own mip chain (null removes it). */
  setEnvironment(img: EnvImage | null): void {
    const gl = this.gl;
    if (this.env) gl.deleteTexture(this.env.tex);
    this.env = null;
    if (!img) return;
    const chain = mipChain(img);
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    chain.forEach((level, i) => gl.texImage2D(gl.TEXTURE_2D, i, gl.RGB16F, level.width, level.height, 0, gl.RGB, gl.FLOAT, level.rgb));
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAX_LEVEL, chain.length - 1);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    this.env = { tex, levels: chain.length };
  }
}

/** Tone maps by their index in TONE_GLSL (and their names in the engine's get_view tone). */
export const TONES = ['reinhard', 'aces', 'none', 'agx', 'neutral'];

const IDENTITY = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);

const SHADOW_VS = `#version 300 es
layout(location=0) in vec3 aPos;
uniform mat4 uLightVP;
uniform mat4 uModel;
void main() { gl_Position = uLightVP * uModel * vec4(aPos, 1.0); }`;

const REFERENCE_VS = `#version 300 es
uniform mat4 uViewProj;
uniform vec3 uOrigin;
uniform vec3 uAxisU;
uniform vec3 uAxisV;
out vec2 vUv;
void main() {
  vec2 c = vec2(float(gl_VertexID & 1), float((gl_VertexID >> 1) & 1));
  vUv = vec2(c.x, 1.0 - c.y);
  gl_Position = uViewProj * vec4(uOrigin + uAxisU * (c.x * 2.0 - 1.0) + uAxisV * (c.y * 2.0 - 1.0), 1.0);
}`;

const REFERENCE_FS = `#version 300 es
precision mediump float;
in vec2 vUv;
uniform sampler2D uImage;
uniform float uOpacity;
out vec4 outColor;
void main() {
  vec4 c = texture(uImage, vUv);
  outColor = vec4(c.rgb, c.a * uOpacity);
}`;

const GROUND_VS = `#version 300 es
uniform mat4 uViewProj;
uniform vec3 uCenter;
uniform float uHalf;
out vec3 vWorld;
out vec2 vLocal;
void main() {
  vec2 c = vec2(float(gl_VertexID & 1), float((gl_VertexID >> 1) & 1)) * 2.0 - 1.0;
  vLocal = c;
  vWorld = uCenter + vec3(c.x, 0.0, c.y) * uHalf;
  gl_Position = uViewProj * vec4(vWorld, 1.0);
}`;

const GROUND_FS = `#version 300 es
precision highp float;
in vec3 vWorld;
in vec2 vLocal;
uniform mat4 uShadowVP;
uniform sampler2D uShadowMap;
out vec4 outColor;
void main() {
  vec4 c = uShadowVP * vec4(vWorld, 1.0);
  vec3 q = c.xyz / c.w * 0.5 + 0.5;
  vec2 texel = 1.0 / vec2(textureSize(uShadowMap, 0));
  float shade = 0.0;
  for (int x = -2; x <= 2; x++)
    for (int y = -2; y <= 2; y++) shade += q.z - 0.004 > texture(uShadowMap, q.xy + vec2(x, y) * texel * 1.5).r ? 1.0 : 0.0;
  float fade = 1.0 - smoothstep(0.6, 1.0, length(vLocal));
  outColor = vec4(0.0, 0.0, 0.0, shade / 25.0 * 0.55 * fade);
}`;

const LINE_VS = `#version 300 es
layout(location=0) in vec3 aPos;
uniform mat4 uViewProj;
uniform mat4 uModel;
void main() {
  gl_Position = uViewProj * uModel * vec4(aPos, 1.0);
  // Pulled toward the camera by a small share of depth so the wire wins against the surface it lies on.
  gl_Position.z -= 0.0006 * gl_Position.w;
}`;

const LINE_FS = `#version 300 es
precision mediump float;
uniform vec4 uColor;
out vec4 outColor;
void main() { outColor = uColor; }`;

// A dithered material (uOpacity below 1) leaves the mesh shader's pattern out of the shadow map too, which the
// shadow's filter softens into a lighter shadow.
const SHADOW_FS = `#version 300 es
precision mediump float;
uniform float uOpacity;
out vec4 outColor;
void main() {
  if (uOpacity < 0.999) {
    float gate = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    if (uOpacity <= gate) discard;
  }
  outColor = vec4(1.0);
}`;

export interface Lighting {
  /** Light lit (PBR) shading with the environment image. */
  environment: boolean;
  /** Show the environment behind the model. */
  background: boolean;
  /** Turn of the environment about the vertical, in radians. */
  rotation: number;
  exposure: number;
  /** The three fixed lights' share when an environment lights the scene. */
  lights: number;
  tone: string;
  /** Colour grading before the tone map: contrast about mid grey (1 as is), saturation (1 as is), white balance
   * (negative cooler, positive warmer). */
  contrast: number;
  saturation: number;
  temperature: number;
  /** How blurred the background is, 0 sharp to 1 fully blurred. */
  blur: number;
  /** The key light, in degrees: azimuth from straight ahead (or world +z), elevation above the horizon. */
  keyAzimuth: number;
  keyElevation: number;
  keyIntensity: number;
  /** Linear 0..1 colour. */
  keyColor: [number, number, number];
  /** The key light turns with the view (a headlight) or stays put in the world. */
  keyFollowsView: boolean;
  /** The key light casts shadows. */
  shadows: boolean;
  /** A shadow catcher: an invisible floor under the scene that shows only the shadow cast on it. */
  ground: boolean;
  /** Up to three added lights. */
  extra: LightSpec[];
}

/** An object's light transport in lit shading (the engine's set_material). */
export interface ObjectMaterial {
  subsurface: number;
  subsurfaceColor: [number, number, number];
  subsurfaceRadius: number;
  transmission: number;
  ior: number;
  /** How the surface covers what is behind it (the engine's set_material blend), and its opacity. */
  blend: 'opaque' | 'dithered' | 'additive';
  opacity: number;
  /** Its paint is kept in linear light rather than as display colours. */
  linear?: boolean;
  /** Its mesh is strands, with this many points each; 0 or absent for a surface. */
  strands?: number;
}

export interface LightSpec {
  azimuth: number;
  elevation: number;
  intensity: number;
  color: [number, number, number];
  followsView: boolean;
  /** Added lights only: directional (shines alike everywhere) or a spot (a point shining in a cone, falling off with
   * distance). A spot sits in the azimuth and elevation's direction from the scene's centre and aims at it. */
  kind?: 'directional' | 'spot';
  /** Spot: how far out it sits, in scene radii (its strength is `intensity` at the centre whatever the distance). */
  distance?: number;
  /** Spot: the cone's full angle in degrees, and how much of its edge fades (0 hard to 1). */
  cone?: number;
  softness?: number;
}

const BG_VS = `#version 300 es
out vec2 vNdc;
void main() {
  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2)) * 2.0 - 1.0;
  vNdc = p;
  gl_Position = vec4(p, 1.0, 1.0);
}`;

const BG_FS = `#version 300 es
precision highp float;
in vec2 vNdc;
uniform mat4 uInvViewProj;
uniform sampler2D uEnv;
uniform float uEnvRot;
uniform float uExposure;
uniform float uBlur;
out vec4 outColor;
const float PI_ = 3.14159265;
${TONE_GLSL}
void main() {
  vec4 a = uInvViewProj * vec4(vNdc, -1.0, 1.0);
  vec4 b = uInvViewProj * vec4(vNdc, 1.0, 1.0);
  vec3 d = normalize(b.xyz / b.w - a.xyz / a.w);
  float az = atan(d.x, d.z) + uEnvRot;
  vec3 c = textureLod(uEnv, vec2(fract((az + PI_) / (2.0 * PI_)), acos(clamp(d.y, -1.0, 1.0)) / PI_), uBlur).rgb * uExposure;
  outColor = vec4(tonemap(c), 1.0);
}`;

const GRADIENT_FS = `#version 300 es
precision highp float;
in vec2 vNdc;
uniform vec3 uTop;
uniform vec3 uBottom;
uniform float uMid;
uniform float uVignette;
uniform vec2 uSize;
out vec4 outColor;
float hash(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }
void main() {
  vec2 uv = vNdc * 0.5 + 0.5;
  float m = clamp(uMid, 0.05, 0.95);
  float t = uv.y < m ? 0.5 * uv.y / m : 0.5 + 0.5 * (uv.y - m) / (1.0 - m);
  vec3 c = mix(uBottom, uTop, smoothstep(0.0, 1.0, t));
  vec2 d = (uv - vec2(0.5, 0.55)) * vec2(uSize.x / max(uSize.y, 1.0), 1.0);
  c *= 1.0 - uVignette * smoothstep(0.25, 1.15, length(d));
  c += (hash(gl_FragCoord.xy) - 0.5) / 255.0;
  outColor = vec4(c, 1.0);
}`;

const FLOOR_FS = `#version 300 es
precision highp float;
in vec2 vNdc;
uniform mat4 uInvViewProj;
uniform vec3 uEye;
uniform vec3 uViewDir;
uniform float uOrtho;
uniform float uScale;
uniform float uFrac;
uniform float uFade;
uniform vec3 uLine;
uniform float uAlpha;
out vec4 outColor;
vec3 unproject(float z) { vec4 p = uInvViewProj * vec4(vNdc, z, 1.0); return p.xyz / p.w; }
float lines(vec2 p, float step) {
  vec2 c = p / step;
  vec2 w = max(fwidth(c), vec2(1e-5));
  vec2 g = abs(fract(c - 0.5) - 0.5) / w;
  return 1.0 - min(min(g.x, g.y), 1.0);
}
void main() {
  vec3 a = unproject(-1.0);
  vec3 b = unproject(1.0);
  vec3 dir = b - a;
  if (abs(dir.y) < 1e-7) discard;
  float t = -a.y / dir.y;
  if (t < 0.0 || t > 1.0) discard;
  vec3 p = a + dir * t;
  vec3 toEye = uOrtho > 0.5 ? -uViewDir : normalize(uEye - p);
  float grazing = smoothstep(0.04, 0.3, abs(toEye.y));
  float fade = 1.0 - smoothstep(uFade * 0.3, uFade, length(p.xz - uEye.xz));
  float minor = lines(p.xz, uScale * 0.1) * (1.0 - uFrac) * 0.45;
  float major = lines(p.xz, uScale);
  float big = lines(p.xz, uScale * 10.0) * uFrac;
  vec2 axis = 1.0 - min(abs(p.xz) / max(fwidth(p.xz) * 1.5, vec2(1e-5)), vec2(1.0));
  float grid = max(minor, max(major * 0.75, big * 0.75));
  vec3 color = uLine;
  float alpha = grid * uAlpha;
  if (axis.y > 0.0) { color = mix(color, vec3(0.85, 0.3, 0.32), axis.y); alpha = max(alpha, axis.y * 0.9); }
  if (axis.x > 0.0) { color = mix(color, vec3(0.3, 0.48, 0.9), axis.x); alpha = max(alpha, axis.x * 0.9); }
  alpha *= fade * grazing;
  if (alpha < 0.004) discard;
  outColor = vec4(color, alpha);
}`;

/** What the active object shows while sculpting: the dab's point under the pointer (the shader finds every symmetry
 * copy from it, the mirrors and the Radial count), the brush radius and falloff (17 weights, centre to rim) for a reach
 * drawn without the engine's weights, and the symmetry planes it mirrors across. */
export interface Guides {
  point: [number, number, number] | null;
  radius: number;
  ring: boolean;
  /** Whether the symmetry copies get their dots and rings too, or only the pointer's own. */
  copies: boolean;
  reach: boolean;
  fall: number[];
  color: [number, number, number];
  mirror: [boolean, boolean, boolean];
  radial: number;
  lines: boolean;
  center: [number, number, number];
}

/** The viewport's backdrop: a vertical studio gradient (with a vignette) or a flat colour, and the floor grid. */
export interface Backdrop {
  mode: 'gradient' | 'color';
  top: [number, number, number];
  bottom: [number, number, number];
  mid: number;
  vignette: number;
  grid: boolean;
  gridColor: [number, number, number];
}

export function hexColor(css: string): [number, number, number] | null {
  const m = /^#?([0-9a-f]{6}|[0-9a-f]{3})$/i.exec(css.trim());
  if (!m) return null;
  const v = parseInt(m[1].length === 3 ? m[1].replace(/./g, '$&$&') : m[1], 16);
  return [((v >> 16) & 255) / 255, ((v >> 8) & 255) / 255, (v & 255) / 255];
}
