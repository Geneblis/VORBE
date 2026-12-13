import React from 'react';
import { AssetKind, EntityKind } from '../engine/types';

interface IconProps {
  className?: string;
}

/** Custom VORBE Engine geometric hexagonal forge emblem */
export function VorbeLogoMark({ className = 'w-5 h-5' }: IconProps) {
  return (
    <svg viewBox="0 0 24 24" fill="none" className={className} aria-hidden="true">
      <path
        d="M12 2L20.5 6.9V17.1L12 22L3.5 17.1V6.9L12 2Z"
        stroke="#e06c38"
        strokeWidth="1.75"
        fill="#272d38"
      />
      <path
        d="M7.6 8.6L12 16.4L16.4 8.6"
        stroke="#e2e7f0"
        strokeWidth="2.1"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
      <circle cx="12" cy="7.5" r="1.35" fill="#478cbf" />
    </svg>
  );
}

/** Godot-inspired color-coded ECS Node icon font glyphs */
export function EntityKindIcon({
  kind,
  className = 'w-4 h-4 shrink-0',
}: {
  kind: EntityKind;
  className?: string;
}) {
  switch (kind) {
    case 'WorldRoot':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <circle cx="8" cy="8" r="5.5" stroke="#fc7f7f" strokeWidth="1.5" />
          <circle cx="8" cy="8" r="2" fill="#fc7f7f" />
        </svg>
      );
    case 'Camera3d':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <rect x="2" y="4.5" width="7.5" height="7" rx="1.2" stroke="#fc7f7f" strokeWidth="1.4" />
          <path d="M9.5 6.8L14 4.5V11.5L9.5 9.2V6.8Z" fill="#fc7f7f" />
        </svg>
      );
    case 'DirectionalLight':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <circle cx="8" cy="8" r="3" fill="#f5c26b" />
          <path
            d="M8 1.5V3.3M8 12.7V14.5M1.5 8H3.3M12.7 8H14.5M3.4 3.4L4.7 4.7M11.3 11.3L12.6 12.6M12.6 3.4L11.3 4.7M4.7 11.3L3.4 12.6"
            stroke="#f5c26b"
            strokeWidth="1.35"
            strokeLinecap="round"
          />
        </svg>
      );
    case 'Mesh3d':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <path
            d="M8 2L13.5 5.1V10.9L8 14L2.5 10.9V5.1L8 2Z"
            stroke="#fc7f7f"
            strokeWidth="1.4"
            strokeLinejoin="round"
          />
          <path d="M8 8V14M8 8L13.5 5.1M8 8L2.5 5.1" stroke="#fc7f7f" strokeWidth="1.2" />
        </svg>
      );
    case 'Sprite2d':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <rect x="2.2" y="2.2" width="11.6" height="11.6" rx="1.6" stroke="#8da5f3" strokeWidth="1.4" />
          <circle cx="6" cy="6" r="1.2" fill="#8da5f3" />
          <path d="M3.5 12L6.8 8.7L9.3 11.2L11.2 9.4L13 12H3.5Z" fill="#8da5f3" />
        </svg>
      );
    case 'AnimationPlayer':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <rect x="2" y="2.5" width="12" height="11" rx="1.5" stroke="#8eef97" strokeWidth="1.4" />
          <path d="M6.4 5.5L11 8L6.4 10.5V5.5Z" fill="#8eef97" />
        </svg>
      );
  }
}

/** Built-in system asset icon glyphs (script, sprite, scene, 3D model, material, audio, config) */
export function AssetKindIcon({
  kind,
  className = 'w-4 h-4 shrink-0',
}: {
  kind: AssetKind;
  className?: string;
}) {
  switch (kind) {
    case 'folder':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <path
            d="M2 4.2C2 3.5 2.5 3 3.2 3H6.2L7.5 4.4H12.8C13.5 4.4 14 4.9 14 5.6V11.8C14 12.5 13.5 13 12.8 13H3.2C2.5 13 2 12.5 2 11.8V4.2Z"
            fill="#4b6884"
            stroke="#7aa2c7"
            strokeWidth="1.1"
          />
        </svg>
      );
    case 'rust_script':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <path
            d="M3.5 2H10L13 5V13.5C13 13.8 12.8 14 12.5 14H3.5C3.2 14 3 13.8 3 13.5V2.5C3 2.2 3.2 2 3.5 2Z"
            fill="#2d2320"
            stroke="#e06c38"
            strokeWidth="1.25"
          />
          <path d="M5.5 8.5L7.1 7L5.5 5.5M8.4 10.2H10.8" stroke="#f09568" strokeWidth="1.3" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
      );
    case 'sprite':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <rect x="2" y="2" width="12" height="12" rx="1.6" fill="#232a3c" stroke="#8da5f3" strokeWidth="1.3" />
          <circle cx="5.8" cy="5.8" r="1.2" fill="#8da5f3" />
          <path d="M3.5 12.2L6.8 8.8L9.2 11L11.2 9.1L13 12.2H3.5Z" fill="#8da5f3" />
        </svg>
      );
    case 'scene':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <rect x="2" y="3" width="12" height="10" rx="1.5" fill="#1e2d34" stroke="#5ec2b7" strokeWidth="1.3" />
          <path d="M2 6H14M5 3L6.5 6M9.5 3L11 6" stroke="#5ec2b7" strokeWidth="1.2" />
          <circle cx="8" cy="9.7" r="1.4" fill="#5ec2b7" />
        </svg>
      );
    case 'model3d':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <path
            d="M8 1.8L13.5 4.9V11.1L8 14.2L2.5 11.1V4.9L8 1.8Z"
            fill="#322328"
            stroke="#fc7f7f"
            strokeWidth="1.3"
            strokeLinejoin="round"
          />
          <path d="M8 8V14.2M8 8L13.5 4.9M8 8L2.5 4.9" stroke="#fc7f7f" strokeWidth="1.1" />
        </svg>
      );
    case 'material':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <circle cx="8" cy="8" r="5.5" fill="#2c293a" stroke="#c39cf6" strokeWidth="1.3" />
          <path d="M8 2.5A5.5 5.5 0 0 1 13.5 8H8V2.5Z" fill="#c39cf6" fillOpacity="0.65" />
          <circle cx="5.8" cy="5.8" r="1.1" fill="#e9ddff" />
        </svg>
      );
    case 'audio':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <path
            d="M3 9.5V6.5M5.5 11.5V4.5M8 13V3M10.5 10.5V5.5M13 9V7"
            stroke="#8eef97"
            strokeWidth="1.5"
            strokeLinecap="round"
          />
        </svg>
      );
    case 'config':
      return (
        <svg viewBox="0 0 16 16" fill="none" className={className} aria-hidden="true">
          <rect x="2.5" y="2.5" width="11" height="11" rx="2" fill="#272d38" stroke="#9aa7bd" strokeWidth="1.3" />
          <path d="M5.2 6H10.8M5.2 8.5H9.2M5.2 11H10.2" stroke="#9aa7bd" strokeWidth="1.2" strokeLinecap="round" />
        </svg>
      );
  }
}
