-- Fully pipelined square root: ROOT_BITS stages, one result per clock.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library math_lib;
use math_lib.sqrt_pkg.all;

entity sqrt_pipe is
  generic (ROOT_BITS : positive range 1 to 32 := 12);
  port (
    clk       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    radicand  : in  unsigned(2 * ROOT_BITS - 1 downto 0);
    out_valid : out std_ulogic;
    root      : out unsigned(ROOT_BITS - 1 downto 0);
    remainder : out unsigned(ROOT_BITS downto 0)
  );
end entity sqrt_pipe;

architecture pipelined of sqrt_pipe is
  signal stages : sqrt_state_array(0 to ROOT_BITS) := (others => EMPTY_STATE);
  signal valids : std_ulogic_vector(0 to ROOT_BITS) := (others => '0');
begin
  stages(0) <= load(radicand, ROOT_BITS);
  valids(0) <= in_valid;

  pipe : for i in 1 to ROOT_BITS generate
    stage : process (clk) is
      variable s : sqrt_state;
    begin
      if rising_edge(clk) then
        s := stages(i - 1);
        restoring_step(s, ROOT_BITS);
        stages(i) <= s;
        valids(i) <= valids(i - 1);
      end if;
    end process stage;
  end generate pipe;

  out_valid <= valids(ROOT_BITS);
  root      <= stages(ROOT_BITS).root(ROOT_BITS - 1 downto 0);
  remainder <= stages(ROOT_BITS).remainder(ROOT_BITS downto 0);
end architecture pipelined;
