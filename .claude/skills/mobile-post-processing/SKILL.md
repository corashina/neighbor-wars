---
name: mobile-post-processing
description: "Post-processing on slow graphics cards: all effects in one step, what each effect costs, which to avoid, and which suit this game. Use when adding or changing an effect over the finished picture, such as sharpening, contrast, rim, grain, outline or glow. Not for the math of one effect (`shader-dev`)."
---

# Post-processing on slow graphics cards

From [unity-shader-agent-skills](https://github.com/adevra/unity-shader-agent-skills) (MIT, see `LICENSE`). The set-up in C# is left out, the rest is unchanged from "Core rules" on.

## How to use it here

The skill is written for Unity on phones. A PC without a graphics card of its own has the same limits, so its rules and its order of costs hold here. Its code does not.

- **All effects share the last step in `finish.rs`** (`JOIN_FRAGMENT`). A new effect goes in there, or into a free channel of the corners at half size. A step of its own is not allowed (`ART_DIRECTION.md`).
- **Count texture reads, not effects.** Contrast, grain, rim and colour cost next to nothing. The four reads around a pixel are there already, for the sharpening, so an outline could share them.
- **What must look the same on every PC goes into `grade()`** in `shader.rs`, which costs no step at all. Only what one can do without goes into `finish.rs`.
- The rules about HDR do not apply: the picture has 8 bits for each colour. So bright places are rolled off in `grade()`, before they are cut.
- We have dark corners although the list says to avoid them. They run at half size, up to 22 m, and only on PCs that keep up.

## Which effects suit this game

Tried on 2026-12-27 with real pictures by day, at sunset, at night, in a room and with a broken house.

| Effect | Verdict |
|---|---|
| Sharpening that spares strong edges | Yes. Brings out wood, bricks and grass |
| Light on outer edges, shade behind things in front | Yes, weak. People and fences stand out |
| Softer whites, deeper dark tones | Yes. Leave the darkest tones alone, or rooms get too dark |
| Grain | Only so weak that one does not see it in a still picture |
| Thin dark outlines | Possible, but it changes the style |
| Motion blur, blur in the distance, colour fringes | No. They cost reads and hide what comes at the player |
| More glow, one tint over everything | No. They wash the colours out and look machine-made |

## CORE RULES

1. **Every post-processing pass costs a full-screen blit** — reading the entire framebuffer from main memory and writing it back. On tiled mobile GPUs, this flushes tile memory. Budget 0.5–2ms per pass on mid-range mobile.

2. **Combine all effects into a single pass whenever possible.** Unity's default post-processing stack runs each effect as a separate pass. On mobile, this alone can add 6ms+ (measured: vignette alone = 6ms on some devices). Use a single-pass approach instead.

3. **Disable HDR unless you specifically need Bloom.** HDR doubles framebuffer bandwidth (16-bit float vs 8-bit per channel). If you only need color grading, apply it in LDR.

4. **Bloom is the most expensive default effect on mobile.** It requires downsampling, blurring, and upsampling — multiple passes. If you need it, reduce iterations (2–3 max), use a half-resolution blur, and skip the high-quality prefilter.

5. **Never use Motion Blur or Depth of Field on mobile.** They require multiple texture samples per fragment across multiple passes.

6. **Prefer Renderer Features over Volume-based post-processing** for custom effects in URP. Renderer Features give you direct control over when and how the blit happens.

---

## SINGLE-PASS POST-PROCESSING TEMPLATE

This approach combines vignette + color grading + simple bloom in one pass:

```hlsl
Shader "Mobile/PostProcess_SinglePass"
{
    Properties
    {
        _MainTex ("Source", 2D) = "white" {}
        _VignetteIntensity ("Vignette Intensity", Range(0, 1)) = 0.3
        _VignetteRadius ("Vignette Radius", Range(0, 1)) = 0.7
        _Contrast ("Contrast", Range(0.5, 1.5)) = 1.1
        _Saturation ("Saturation", Range(0, 2)) = 1.1
        _Brightness ("Brightness", Range(0.5, 1.5)) = 1.0
    }
    
    SubShader
    {
        Tags { "RenderPipeline" = "UniversalPipeline" }
        
        Pass
        {
            ZTest Always ZWrite Off Cull Off
            
            HLSLPROGRAM
            #pragma vertex vert
            #pragma fragment frag
            
            #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl"
            
            CBUFFER_START(UnityPerMaterial)
                half _VignetteIntensity;
                half _VignetteRadius;
                half _Contrast;
                half _Saturation;
                half _Brightness;
            CBUFFER_END
            
            TEXTURE2D(_MainTex); SAMPLER(sampler_MainTex);
            
            struct Attributes { float4 positionOS : POSITION; float2 uv : TEXCOORD0; };
            struct Varyings  { float4 positionCS : SV_POSITION; float2 uv : TEXCOORD0; };
            
            Varyings vert(Attributes v)
            {
                Varyings o;
                o.positionCS = TransformObjectToHClip(v.positionOS.xyz);
                o.uv = v.uv;
                return o;
            }
            
            half4 frag(Varyings i) : SV_Target
            {
                half4 color = SAMPLE_TEXTURE2D(_MainTex, sampler_MainTex, i.uv);
                
                // --- Vignette (no extra texture sample) ---
                half2 uvCentered = i.uv - 0.5h;
                half vignette = 1.0h - saturate(
                    length(uvCentered) / _VignetteRadius
                );
                vignette = smoothstep(0.0h, 1.0h, vignette);
                color.rgb *= lerp(1.0h, vignette, _VignetteIntensity);
                
                // --- Brightness / Contrast ---
                color.rgb *= _Brightness;
                color.rgb = (color.rgb - 0.5h) * _Contrast + 0.5h;
                
                // --- Saturation ---
                half luminance = dot(color.rgb, half3(0.2126h, 0.7152h, 0.0722h));
                color.rgb = lerp(luminance.xxx, color.rgb, _Saturation);
                
                return saturate(color);
            }
            ENDHLSL
        }
    }
}
```

---

## MOBILE-SAFE EFFECTS (COST RANKING)

| Effect | Cost | Mobile Verdict | Notes |
|--------|------|----------------|-------|
| Color grading (LDR) | ~0.1ms | **SAFE** | Pure math, no extra samples |
| Vignette | ~0.1ms | **SAFE** | UV distance calculation only |
| Film grain | ~0.2ms | **SAFE** | Noise from UV math, no texture |
| Simple outline (depth) | ~0.5ms | **CAUTION** | Requires depth texture + 4 neighbor samples |
| Bloom (2-iteration) | ~1-2ms | **CAUTION** | Use half-res, 2 iterations max |
| Chromatic aberration | ~0.3ms | **CAUTION** | 3 texture samples instead of 1 |
| Blur (single-pass box) | ~0.5ms | **CAUTION** | Use 4-tap box blur, never Gaussian |
| Motion blur | ~3-5ms | **AVOID** | Multiple samples along velocity |
| Depth of field | ~3-5ms | **AVOID** | CoC calculation + variable blur |
| Screen-space reflections | ~4-8ms | **AVOID** | Ray marching in screen space |
| Ambient occlusion (SSAO) | ~2-4ms | **AVOID** | Multiple depth samples per fragment |

---

## REFERENCE REPOS

| Repo | Purpose | Why It Matters |
|------|---------|----------------|
| [demonixis/FastPostProcessing](https://github.com/demonixis/FastPostProcessing) | Single-pass mobile post-FX | **Go-to for mobile.** Everything in one pass. |
| [TPiotr/SimpleMobilePostProcessing-Unity](https://github.com/TPiotr/SimpleMobilePostProcessing-Unity) | Blur + vignette | Created because Unity's vignette cost 6ms alone |
| [yahiaetman/URPCustomPostProcessingStack](https://github.com/yahiaetman/URPCustomPostProcessingStack) | URP Volume-compatible custom FX | 8 example effects with proper URP integration |
| [QianMo/X-PostProcessing-Library](https://github.com/QianMo/X-PostProcessing-Library) | Dozens of effects (MIT) | Desktop-quality reference; adapt for mobile |
| [GarrettGunnell/Post-Processing](https://github.com/GarrettGunnell/Post-Processing) | Modular bloom/grade/edge | Notes on single-pass condensation |

---

## SOURCES

- Febucci: Custom Post-Processing in URP — https://blog.febucci.com/2022/05/custom-post-processing-in-urp/
- ARM Community: Post-Processing on Mobile — https://community.arm.com/arm-community-blogs/b/graphics-gaming-and-vr-blog/posts/post-processing-effects-on-mobile-optimization-and-alternatives
- Unity Forum: Unity 6 Mobile Tips (Bloom/HDR benchmarks) — https://discussions.unity.com/t/unity-6-mobile-graphics-optimization-tips-and-tricks/1593293
- Android Developer: URP Asset Settings — https://developer.android.com/develop/xr/unity/performance/urp-asset-settings
- UWA Blog: Bloom Optimization — https://blog.en.uwa4d.com/2022/12/28/unity-mobile-game-performance-optimization-the-balance-between-graphics-performance-and-gpu-pressure/
