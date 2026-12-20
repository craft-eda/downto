library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity tick_gen is
  generic (CLK_HZ : positive := 100_000_000);
  port (
    clk     : in  std_ulogic;
    tick_ms : out std_ulogic;
    tick_us : out std_ulogic
  );
end entity tick_gen;

architecture rtl of tick_gen is
begin
  ms : block is
    generic (MS_DIV : positive);
    port (c : in std_ulogic; t : out std_ulogic);
    port map (c => clk, t => tick_ms);
    signal n : natural range 0 to MS_DIV - 1 := 0;
  begin
    t <= '1' when n = 0 else '0';
    n <= (n + 1) mod MS_DIV when rising_edge(c);
  end block ms;

  us : block is
    generic (DIV : positive);
    generic map (DIV => CLK_HZ / 1_000_000);
    port (c : in std_ulogic; t : out std_ulogic);
    port map (c => clk, t => tick_us);
    signal n : natural range 0 to DIV - 1 := 0;
  begin
    t <= '1' when n = 0 else '0';
    n <= (n + 1) mod DIV when rising_edge(c);
  end block us;
end architecture rtl;
