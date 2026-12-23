-- The subtype of an external name of a record with an element of an
-- unconstrained array type views each element: fewer elements than the
-- object's is an error, more a warning (LRM 8.7, 9.2.3). The index of a for
-- generate element over an enumeration type must be of that type, so an
-- integer index is reported and a literal of the type names the block.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal r : urec
-- CHECK-NEXT:   external signal .top.r : urec -> ?
-- CHECK-NEXT:   external signal .top.r : urec -> :top:r
-- CHECK-NEXT:   external signal .top.r : urec -> :top:r
-- CHECK-NEXT:   external signal .top.eg(1).es : bit -> ?
-- CHECK-NEXT:   external signal .top.eg(green).es : bit -> :top:eg(green):es
-- CHECK-NEXT:   eg(red): for generate
-- CHECK-NEXT:     constant e : color = red
-- CHECK-NEXT:     signal es : bit
-- CHECK-NEXT:   eg(green): for generate
-- CHECK-NEXT:     constant e : color = green
-- CHECK-NEXT:     signal es : bit
-- CHECK-NEXT:   eg(blue): for generate
-- CHECK-NEXT:     constant e : color = blue
-- CHECK-NEXT:     signal es : bit
-- CHECK-NEXT:   q: process
-- CHECK-NEXT: t.vhd:311..352: error[DT0464]: the external name views r at :top:r with 2 elements where it has 4: some of its elements have no matching element in the view (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:370..411: warning[DT0466]: the external name views :top:r with 6 elements where the object has 4: the elements beyond those of the object match none (LRM 8.7, 9.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:579..611: error[DT0460]: the index of eg is not of type color, the type of the parameter of the generate statement (LRM 8.7) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type rec is record a : bit_vector(3 downto 0); b : bit; end record;
  type urec is record a : bit_vector; b : bit; end record;
  type color is (red, green, blue);
end package;
use work.p.all;
entity top is end entity;
architecture rtl of top is
  signal r : urec(a(3 downto 0));
  alias short is << signal .top.r : urec(a(1 downto 0)) >>;
  alias long is << signal .top.r : urec(a(5 downto 0)) >>;
  alias ok is << signal .top.r : urec(a(3 downto 0)) >>;
begin
  eg : for e in color generate
    signal es : bit;
  begin end generate;
  q : process
    alias x is << signal .top.eg(1).es : bit >>;
    alias y is << signal .top.eg(green).es : bit >>;
  begin wait; end process;
end architecture;
