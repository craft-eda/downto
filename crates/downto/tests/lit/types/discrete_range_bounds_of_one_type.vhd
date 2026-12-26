-- Discrete ranges whose bounds have one type, on their own or by the implicit
-- conversion of a universal bound (LRM 5.3.2.2, 9.3.6): literals, universal
-- expressions, attributes, enumeration literals and values, the quotient of
-- physical values, subtype names and indications, and overloaded functions of
-- which one fits.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
entity e is
  generic (w : positive := 4);
end entity;
architecture a of e is
  type color is (red, green, blue);
  subtype warm is color range red to green;
  signal v : bit_vector(0 to 3);
  function f return integer is begin return 1; end function;
  function f return color is begin return red; end function;
  type t1 is array (0 to w - 1, color, warm range red to red, v'range) of bit;
  type t2 is array (red to f, 0 to f) of bit;
begin
  g : for i in w - 1 downto 0 generate end generate;
  process
    variable n : integer;
    variable c : color;
    variable b : bit;
  begin
    for i in 0 to 3 loop n := i; end loop;
    for i in 0 to 2 ** 2 loop n := i; end loop;
    for i in w - 1 downto 0 loop n := i; end loop;
    for i in n to v'length - 1 loop n := i; end loop;
    for i in v'low to v'high loop n := i; end loop;
    for i in v'range loop n := i; end loop;
    for i in v'reverse_range loop n := i; end loop;
    for i in color loop c := i; end loop;
    for i in color range green to blue loop c := i; end loop;
    for i in natural range 0 to 3 loop n := i; end loop;
    for i in red to blue loop c := i; end loop;
    for i in color'left to color'val(1) loop c := i; end loop;
    for i in bit'('0') to '1' loop b := i; end loop;
    for i in 0 to 10 ns / 1 ns loop n := i; end loop;
    for i in time'pos(1 ns) to 5 loop n := i; end loop;
    for i in f to 3 loop n := i; end loop;
    for i in f to blue loop c := i; end loop;
    wait;
  end process;
end architecture;
