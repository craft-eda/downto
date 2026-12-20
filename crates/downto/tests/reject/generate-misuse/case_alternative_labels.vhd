library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity adder_select is
  generic (STYLE : natural range 0 to 2 := 1; WIDTH : positive := 16);
  port (
    a, b : in  unsigned(WIDTH - 1 downto 0);
    sum  : out unsigned(WIDTH downto 0)
  );
end entity adder_select;

architecture rtl of adder_select is
begin
  impl : case STYLE generate
    when ripple : 0 =>
      sum <= ('0' & a) + b;
    when fast : 1 =>
      sum <= resize(a, WIDTH + 1) + resize(b, WIDTH + 1);
    when fast : 2 =>
      sum <= ('0' & a) + ('0' & b);
  end generate impl;
end architecture rtl;
