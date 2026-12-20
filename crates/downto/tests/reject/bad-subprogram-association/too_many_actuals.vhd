library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity saturating_add is
  generic (WIDTH : positive := 10);
  port (
    a, b : in  unsigned(WIDTH - 1 downto 0);
    sum  : out unsigned(WIDTH - 1 downto 0)
  );
end entity saturating_add;

architecture rtl of saturating_add is
  function clip(v : unsigned) return unsigned is
    variable r : unsigned(v'length - 2 downto 0);
  begin
    if v(v'high) = '1' then
      r := (others => '1');
    else
      r := v(v'high - 1 downto v'low);
    end if;
    return r;
  end function;
begin
  sum <= clip(resize(a, WIDTH + 1) + b, WIDTH);
end architecture rtl;
