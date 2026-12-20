-- Iterative square root: one root bit per clock.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library math_lib;
use math_lib.sqrt_pkg.all;

entity sqrt_seq is
  generic (ROOT_BITS : positive range 1 to 32 := 16);
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    start     : in  std_ulogic;
    radicand  : in  unsigned(2 * ROOT_BITS - 1 downto 0);
    ready     : out std_ulogic;
    valid     : out std_ulogic;
    root      : out unsigned(ROOT_BITS - 1 downto 0);
    remainder : out unsigned(ROOT_BITS downto 0)
  );
end entity sqrt_seq;

architecture iterative of sqrt_seq is
  signal state : sqrt_state := EMPTY_STATE;
  signal count : natural range 0 to ROOT_BITS := 0;
begin
  ready <= '1' when count = 0 else '0';

  run : process (clk) is
    variable s : sqrt_state;
  begin
    if rising_edge(clk) then
      valid <= '0';
      if rst = '1' then
        count <= 0;
      elsif count = 0 then
        if start = '1' then
          state <= load(radicand, ROOT_BITS);
          count <= ROOT_BITS;
        end if;
      else
        s := state;
        restoring_step(s, ROOT_BITS);
        state <= s;
        count <= count - 1;
        if count = 1 then
          root      <= s.root(ROOT_BITS - 1 downto 0);
          remainder <= s.remainder(ROOT_BITS downto 0);
          valid     <= '1';
        end if;
      end if;
    end if;
  end process run;
end architecture iterative;
