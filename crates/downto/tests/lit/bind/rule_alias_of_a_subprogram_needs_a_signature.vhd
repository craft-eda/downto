-- An alias of a subprogram or an enumeration literal needs a signature
-- (LRM 6.6.3 b). GHDL agrees; NVC 1.23.1 accepts the literal. An alias of a
-- subtype of an enumeration or physical type brings the literals and units
-- of the base type with it (LRM 6.6.3 c, d).
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:442..443: error[DT0218]: alias g of function f needs a signature
-- CHECK-NEXT: e.vhd:465..466: error[DT0218]: alias r of literal red needs a signature
-- CHECK-NOT: error
-- FILE: e.vhd
package q is
  type color is (red, green);
  subtype warm is color range red to red;
  type len is range 0 to 100 units mm; cm = 10 mm; end units;
  subtype short is len range 0 mm to 10 mm;
  function f return natural;
end package;
package body q is
  function f return natural is begin return 0; end function;
end package body;
entity as1 is
end entity;
architecture a of as1 is
  alias w is work.q.warm;
  alias s is work.q.short;
  alias g is work.q.f;
  alias r is work.q.red;
  constant c1 : w := red;
  constant c2 : s := 3 cm;
begin
end architecture;
