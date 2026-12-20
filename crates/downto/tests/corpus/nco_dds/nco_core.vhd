-- Phase accumulator with offset, quadrant folding through case? and a
-- registered table lookup. Produces sine and cosine with two cycles latency.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library synth_lib;
use synth_lib.nco_pkg.all;

entity nco_core is
  generic (
    ACC_BITS  : positive range 32 to 48 := 32;
    ADDR_BITS : positive := 8;
    AMP_BITS  : positive := 14
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    enable    : in  std_ulogic;
    fcw       : in  unsigned(ACC_BITS - 1 downto 0);
    offset    : in  unsigned(ADDR_BITS + 1 downto 0);
    out_valid : out std_ulogic;
    phase_out : out unsigned(ADDR_BITS + 1 downto 0);
    sine      : out signed(AMP_BITS - 1 downto 0);
    cosine    : out signed(AMP_BITS - 1 downto 0)
  );
end entity nco_core;

architecture rtl of nco_core is
  constant LUT : lut_t := quarter_lut(ADDR_BITS, AMP_BITS);
  constant LAST : natural := 2 ** ADDR_BITS - 1;
  signal acc      : unsigned(ACC_BITS - 1 downto 0) := (others => '0');
  signal phase    : unsigned(ADDR_BITS + 1 downto 0) := (others => '0');
  signal phase_ok : std_ulogic := '0';

  attribute rom_style of LUT : constant is "block";
  attribute latency of rtl : architecture is 2;

  function fold(p : unsigned(ADDR_BITS + 1 downto 0)) return integer is
    variable quad : std_ulogic_vector(1 downto 0) := std_ulogic_vector(p(p'high downto p'high - 1));
    variable k    : natural := to_integer(p(ADDR_BITS - 1 downto 0));
    variable mag  : integer;
  begin
    -- Odd quadrants read the table backwards.
    if (quad(0) ?= '1') = '1' then
      k := LAST - k;
    end if;
    mag := LUT(k);
    case? quad is
      when "0-"   => return mag;
      when "1-"   => return -mag;
      when others => return 0;
    end case?;
  end function fold;
begin
  accumulate : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        acc      <= (others => '0');
        phase_ok <= '0';
      elsif enable = '1' then
        acc      <= acc + fcw;
        phase    <= acc(acc'high downto acc'high - ADDR_BITS - 1) + offset;
        phase_ok <= '1';
      else
        phase_ok <= '0';
      end if;
    end if;
  end process accumulate;

  lookup : process (clk) is
    constant QUARTER : unsigned(ADDR_BITS + 1 downto 0) := to_unsigned(2 ** ADDR_BITS, ADDR_BITS + 2);
  begin
    if rising_edge(clk) then
      out_valid <= phase_ok and not rst;
      phase_out <= phase;
      sine      <= to_signed(fold(phase), AMP_BITS);
      cosine    <= to_signed(fold(phase + QUARTER), AMP_BITS);
    end if;
  end process lookup;
end architecture rtl;
