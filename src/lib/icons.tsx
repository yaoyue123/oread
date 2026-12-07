import type { ReactNode, SVGProps } from "react";

type IconProps = SVGProps<SVGSVGElement> & { size?: number };

function icon(children: ReactNode) {
  return function Icon({ size = 20, ...props }: IconProps) {
    return (
      <svg
        width={size}
        height={size}
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth={1.6}
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
        focusable="false"
        {...props}
      >
        {children}
      </svg>
    );
  };
}

export const FolderOpenIcon = icon(
  <>
    <path d="M3.5 7.5A1.5 1.5 0 0 1 5 6h4l2 2h6.5A1.5 1.5 0 0 1 19 9.5v1" />
    <path d="M3.5 9.5h16.2a1.3 1.3 0 0 1 1.25 1.66l-1.5 6A1.5 1.5 0 0 1 18 18H4.8a1.3 1.3 0 0 1-1.3-1.3V9.5Z" />
  </>,
);

export const SaveIcon = icon(
  <>
    <path d="M5 4h11l3 3v13H5V4Z" />
    <path d="M8 4v6h8V4" />
    <path d="M8 14h8v6H8z" />
  </>,
);

export const PrinterIcon = icon(
  <>
    <path d="M7 9V4h10v5" />
    <path d="M7 17H4V9h16v8h-3" />
    <path d="M7 14h10v6H7z" />
    <path d="M17 12h.01" />
  </>,
);

export const SearchIcon = icon(
  <>
    <circle cx="10.5" cy="10.5" r="6.5" />
    <path d="m15.2 15.2 5 5" />
  </>,
);

export const ZoomInIcon = icon(
  <>
    <circle cx="10.5" cy="10.5" r="6.5" />
    <path d="M10.5 7.5v6M7.5 10.5h6" />
    <path d="m15.2 15.2 5 5" />
  </>,
);

export const ZoomOutIcon = icon(
  <>
    <circle cx="10.5" cy="10.5" r="6.5" />
    <path d="M7.5 10.5h6" />
    <path d="m15.2 15.2 5 5" />
  </>,
);

export const ChevronLeftIcon = icon(<path d="m14.5 6-6 6 6 6" />);
export const ChevronRightIcon = icon(<path d="m9.5 6 6 6-6 6" />);
export const ChevronDownIcon = icon(<path d="m6 9.5 6 6 6-6" />);
export const ChevronUpIcon = icon(<path d="m6 14.5 6-6 6 6" />);

export const FitWidthIcon = icon(
  <>
    <rect x="3" y="5" width="18" height="14" rx="1.5" />
    <path d="M7 9v6M17 9v6M9.5 12H7M15 12h2.5M9.5 12l1.5-1.5M9.5 12l1.5 1.5M14.5 12 13 10.5M14.5 12 13 13.5" />
  </>,
);

export const FitPageIcon = icon(
  <>
    <path d="M4 9V5.5A1.5 1.5 0 0 1 5.5 4H9M15 4h3.5A1.5 1.5 0 0 1 20 5.5V9M20 15v3.5a1.5 1.5 0 0 1-1.5 1.5H15M9 20H5.5A1.5 1.5 0 0 1 4 18.5V15" />
    <rect x="8" y="8" width="8" height="8" rx="1" />
  </>,
);

export const RotateIcon = icon(
  <>
    <path d="M4.5 11a7.5 7.5 0 0 1 12.8-5.3L20 8.5" />
    <path d="M20 4.5v4h-4" />
    <path d="M19.5 13a7.5 7.5 0 0 1-12.8 5.3L4 15.5" />
    <path d="M4 19.5v-4h4" />
  </>,
);

export const SidebarIcon = icon(
  <>
    <rect x="3" y="4" width="18" height="16" rx="2" />
    <path d="M9 4v16" />
    <path d="M5.5 8h1M5.5 12h1M5.5 16h1" />
  </>,
);

export const SunIcon = icon(
  <>
    <circle cx="12" cy="12" r="4" />
    <path d="M12 2.5v2M12 19.5v2M4.6 4.6l1.4 1.4M18 18l1.4 1.4M2.5 12h2M19.5 12h2M4.6 19.4 6 18M18 6l1.4-1.4" />
  </>,
);

export const MoonIcon = icon(<path d="M20 14.5A8.5 8.5 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5Z" />);

export const MonitorIcon = icon(
  <>
    <rect x="3" y="4" width="18" height="12" rx="2" />
    <path d="M8 20h8M12 16v4" />
  </>,
);

export const CloseIcon = icon(<path d="m6 6 12 12M18 6 6 18" />);
export const MinimizeIcon = icon(<path d="M5 12h14" />);
export const MaximizeIcon = icon(<rect x="5" y="5" width="14" height="14" rx="1.5" />);
export const RestoreIcon = icon(
  <>
    <path d="M8 8V5.5A1.5 1.5 0 0 1 9.5 4h9A1.5 1.5 0 0 1 20 5.5v9a1.5 1.5 0 0 1-1.5 1.5H16" />
    <rect x="4" y="8" width="12" height="12" rx="1.5" />
  </>,
);

export const MoreIcon = icon(
  <>
    <circle cx="5" cy="12" r="1" fill="currentColor" stroke="none" />
    <circle cx="12" cy="12" r="1" fill="currentColor" stroke="none" />
    <circle cx="19" cy="12" r="1" fill="currentColor" stroke="none" />
  </>,
);

export const FileTextIcon = icon(
  <>
    <path d="M6 3.5h7l5 5V21H6V3.5Z" />
    <path d="M13 3.5V9h5" />
    <path d="M9 13h6M9 16.5h6" />
  </>,
);

export const BookOpenIcon = icon(
  <>
    <path d="M12 6.5C10.2 4.8 7.8 4 4.5 4v14c3.3 0 5.7.8 7.5 2.5 1.8-1.7 4.2-2.5 7.5-2.5V4c-3.3 0-5.7.8-7.5 2.5Z" />
    <path d="M12 6.5V20.5" />
  </>,
);

export const ListIcon = icon(
  <>
    <path d="M9 6h11M9 12h11M9 18h11" />
    <path d="M4.5 6h.01M4.5 12h.01M4.5 18h.01" />
  </>,
);

export const GridIcon = icon(
  <>
    <rect x="4" y="4" width="6" height="6" rx="1" />
    <rect x="14" y="4" width="6" height="6" rx="1" />
    <rect x="4" y="14" width="6" height="6" rx="1" />
    <rect x="14" y="14" width="6" height="6" rx="1" />
  </>,
);

export const InfoIcon = icon(
  <>
    <circle cx="12" cy="12" r="8.5" />
    <path d="M12 11v5.5M12 7.8h.01" />
  </>,
);

export const KeyboardIcon = icon(
  <>
    <rect x="3" y="6" width="18" height="12" rx="2" />
    <path d="M6.5 10h.01M9.5 10h.01M12.5 10h.01M15.5 10h.01M18 10h.01M7 13.5h10" />
  </>,
);

export const ExternalLinkIcon = icon(
  <>
    <path d="M14 4h6v6" />
    <path d="M20 4 10 14" />
    <path d="M18 14v4.5A1.5 1.5 0 0 1 16.5 20h-11A1.5 1.5 0 0 1 4 18.5v-11A1.5 1.5 0 0 1 5.5 6H10" />
  </>,
);

export const CheckIcon = icon(<path d="m5 12.5 4.5 4.5L19 7" />);
export const ClockIcon = icon(
  <>
    <circle cx="12" cy="12" r="8.5" />
    <path d="M12 7.5V12l3 2" />
  </>,
);

export const TrashIcon = icon(
  <>
    <path d="M4 7h16M9 7V4.5h6V7M6 7l1 13h10l1-13" />
    <path d="M10 11v5M14 11v5" />
  </>,
);

export const ShieldIcon = icon(
  <>
    <path d="M12 3.5 19 6v5.5c0 4.2-2.8 7.4-7 9-4.2-1.6-7-4.8-7-9V6l7-2.5Z" />
    <path d="m9 12 2 2 4-4" />
  </>,
);

export const FullscreenIcon = icon(
  <>
    <path d="M4 9V5.5A1.5 1.5 0 0 1 5.5 4H9M15 4h3.5A1.5 1.5 0 0 1 20 5.5V9M20 15v3.5a1.5 1.5 0 0 1-1.5 1.5H15M9 20H5.5A1.5 1.5 0 0 1 4 18.5V15" />
  </>,
);

export const AlertIcon = icon(
  <>
    <path d="M12 3.5 21 20H3l9-16.5Z" />
    <path d="M12 9v5M12 17h.01" />
  </>,
);

export const ArrowRightIcon = icon(
  <>
    <path d="M4 12h16M15 7l5 5-5 5" />
  </>,
);

export const CopyIcon = icon(
  <>
    <rect x="8" y="8" width="12" height="12" rx="2" />
    <path d="M16 8V5.5A1.5 1.5 0 0 0 14.5 4h-9A1.5 1.5 0 0 0 4 5.5v9A1.5 1.5 0 0 0 5.5 16H8" />
  </>,
);

export function BrandMark({ size = 30 }: { size?: number }) {
  return (
    <span className="brand-mark" style={{ width: size, height: size }}>
      <svg viewBox="0 0 32 32" width={size} height={size} aria-hidden="true">
        <path
          d="M7 8.4c3.1-.5 5.7.3 9 2.1 3.3-1.8 5.9-2.6 9-2.1v15.1c-3.1-.4-5.7.4-9 2.1-3.3-1.7-5.9-2.5-9-2.1V8.4Z"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.7"
          strokeLinejoin="round"
        />
        <path d="M16 10.6v14.7" stroke="currentColor" strokeWidth="1.7" />
        <path d="M10.4 13.2c1.6-.1 2.9.3 4.1 1M10.4 17c1.6-.1 2.9.3 4.1 1" stroke="currentColor" strokeWidth="1.3" strokeLinecap="round" />
      </svg>
    </span>
  );
}
