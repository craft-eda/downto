-- One Goertzel resonator. Samples arrive with in_valid; on the last sample
-- of a block (last = '1') the squared magnitude is computed and the state
-- cleared.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library tone_lib;
use tone_lib.dtmf_pkg.all;

entity goertzel_bin is
  generic (
    COEF       : integer := 0;
    DATA_BITS  : positive := 12
  );
  port (
    clk         : in  std_ulogic;
    rst         : in  std_ulogic;
    in_valid    : in  std_ulogic;
    last        : in  std_ulogic;
    x           : in  signed(DATA_BITS - 1 downto 0);
    power_valid : out std_ulogic;
    power       : out power_t
  );
end entity goertzel_bin;

architecture rtl of goertzel_bin is
  constant C : signed(17 downto 0) := to_signed(COEF, 18);
  signal s1, s2 : signed(31 downto 0) := (others => '0');
begin
  resonate : process (clk) is
    variable prod : signed(49 downto 0);
    variable s0   : signed(31 downto 0);
    variable p    : signed(81 downto 0);
    variable cross : signed(81 downto 0);
  begin
    if rising_edge(clk) then
      power_valid <= '0';
      if rst = '1' then
        s1 <= (others => '0');
        s2 <= (others => '0');
      elsif in_valid = '1' then
        prod := C * s1;
        s0   := resize(x, 32) + resize(shift_right(prod, COEF_FRAC), 32) - s2;
        if last = '1' then
          -- |X|^2 = s0^2 + s1^2 - coef * s0 * s1 after the final sample.
          p     := resize(s0 * s0, 82) + resize(s1 * s1, 82);
          cross := shift_right(resize(s0 * s1, 64) * C, COEF_FRAC);
          power <= resize(p - cross, 64);
          power_valid <= '1';
          s1 <= (others => '0');
          s2 <= (others => '0');
        else
          s2 <= s1;
          s1 <= s0;
        end if;
      end if;
    end if;
  end process resonate;
end architecture rtl;
