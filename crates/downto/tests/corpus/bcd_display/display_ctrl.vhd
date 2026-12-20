library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.display_pkg.all;

entity display_ctrl is
  generic (
    WIDTH      : positive := 14;
    CLK_HZ     : positive := 50_000_000;
    REFRESH_HZ : positive := 1_000;
    BANNER     : string := "HELP"
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    value     : in  unsigned(WIDTH - 1 downto 0);
    show_text : in  std_ulogic;
    anodes    : out std_ulogic_vector(decimal_digits(WIDTH) - 1 downto 0);
    segments  : out segments_t
  );
end entity display_ctrl;

architecture rtl of display_ctrl is
  constant DIGITS     : positive := decimal_digits(WIDTH);
  constant DIVIDER    : positive := CLK_HZ / (REFRESH_HZ * DIGITS);
  constant TEXT_GLYPH : glyph_vector(0 to DIGITS - 1) := to_glyphs(right_justify(BANNER, DIGITS));

  signal bcd     : unsigned(4 * DIGITS - 1 downto 0);
  signal glyphs  : glyph_vector(0 to DIGITS - 1);
  signal divider_count : natural range 0 to DIVIDER - 1 := 0;
  signal active  : natural range 0 to DIGITS - 1 := 0;
begin
  assert DIVIDER >= 1 report "refresh rate too high for clock" severity failure;
  assert BANNER'length <= DIGITS
    report "banner """ & BANNER & """ truncated to " & integer'image(DIGITS) & " digits"
    severity note;

  bcd <= to_bcd(value, DIGITS);

  glyph_gen : for d in 0 to DIGITS - 1 generate
    constant POS : natural := DIGITS - 1 - d;
  begin
    glyphs(POS) <= TEXT_GLYPH(POS) when show_text = '1' else
                   ' ' when d > 0 and bcd(4 * DIGITS - 1 downto 4 * d) = 0 else
                   digit_glyph(bcd(4 * d + 3 downto 4 * d));
  end generate glyph_gen;

  scan : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        divider_count <= 0;
        active <= 0;
      elsif divider_count = DIVIDER - 1 then
        divider_count <= 0;
        active <= (active + 1) mod DIGITS;
      else
        divider_count <= divider_count + 1;
      end if;
    end if;
  end process scan;

  drive : process (all) is
  begin
    anodes <= (others => '0');
    anodes(active) <= '1';
    segments <= SEG_TABLE(glyphs(DIGITS - 1 - active));
  end process drive;
end architecture rtl;
