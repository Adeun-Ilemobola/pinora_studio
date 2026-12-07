export function WorkbenchDrawing() {
  return (
    <svg
      className="workbench-drawing"
      viewBox="0 0 320 140"
      fill="none"
      aria-hidden="true"
    >
      <path
        className="drawing-grid"
        d="M0 120H320M20 0V140M60 0V140M100 0V140M140 0V140M180 0V140M220 0V140M260 0V140M300 0V140M0 40H320M0 80H320"
      />
      <path
        className="drawing-line"
        d="M87 70H130V40H190V70H235M160 60V104"
      />
      <rect x="30" y="44" width="74" height="51" rx="8" />
      <rect x="124" y="12" width="74" height="51" rx="8" />
      <rect x="217" y="44" width="74" height="51" rx="8" />
      <rect x="134" y="98" width="52" height="27" rx="6" />
      <path
        className="drawing-line"
        d="M53 62h28M53 70h16M53 78h22M147 30h28M147 38h16M147 46h22M240 62h28M240 70h16M240 78h22M147 111h26"
      />
      <circle cx="160" cy="81" r="4" className="drawing-dot" />
    </svg>
  );
}
