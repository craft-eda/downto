library ieee;
use ieee.std_logic_1164.all;

entity half_adder is
  port (a, b : in std_ulogic; s, c : out std_ulogic);
end entity half_adder;

architecture rtl of half_adder is
begin
  s <= a xor b;
  c <= a and b;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity full_adder is
  port (a, b, cin : in std_ulogic; s, cout : out std_ulogic);
end entity full_adder;

architecture structural of full_adder is
  signal s1, c1, c2 : std_ulogic;
begin
  ha1 : entity work.half_adder port map (a, b, s1, c1);
  ha2 : entity work.half_adder port map (s1, cin, s, c2, cout);
  cout <= c1 or c2;
end architecture structural;
