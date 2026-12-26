-- The bounds of a discrete range have one type, in the range of a loop or
-- generate parameter and of an array type definition (LRM 5.3.2.2, 10.10,
-- 11.8). Where a bound tells the type alone, the other is of the wrong type.
-- A range that is not of a discrete type has only that error.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:277..285: error[DT0302]: the bounds of a discrete range must have the same discrete type, and the left bound is of type universal_integer and the right bound of type bit or character (LRM 5.3.2.2)
-- CHECK-NEXT: t.vhd:315..324: error[DT0302]: the bounds of a discrete range must have the same discrete type, and the left bound is of type universal_integer and the right bound of type boolean (LRM 5.3.2.2)
-- CHECK-NEXT: t.vhd:354..364: error[DT0302]: the bounds of a discrete range must have the same discrete type, and the left bound is of type integer and the right bound of type color (LRM 5.3.2.2)
-- CHECK-NEXT: t.vhd:54..59: note: type of the expression declared here
-- CHECK-NEXT: t.vhd:394..400: error[DT0308]: a discrete range must be of a discrete type, not array
-- CHECK-NEXT: t.vhd:432..440: error[DT0302]: the bounds of a discrete range must have the same discrete type, and the left bound is of type universal_integer and the right bound of type bit or character (LRM 5.3.2.2)
-- CHECK-NEXT: t.vhd:480..490: error[DT0302]: the bounds of a discrete range must have the same discrete type, and the left bound is of type integer and the right bound of type color (LRM 5.3.2.2)
-- CHECK-NEXT: t.vhd:54..59: note: type of the expression declared here
-- CHECK-NEXT: t.vhd:545..553: error[DT0302]: the bounds of a discrete range must have the same discrete type, and the left bound is of type universal_integer and the right bound of type bit or character (LRM 5.3.2.2)
-- CHECK-NEXT: t.vhd:588..594: error[DT0302]: the bounds of a discrete range must have the same discrete type, and the left bound is of type integer and the right bound of type bit (LRM 5.3.2.2)
-- CHECK-NEXT: t.vhd:629..643: error[DT0302]: the bounds of a discrete range must have the same discrete type, and the left bound is of type bit and the right bound of type integer (LRM 5.3.2.2)
-- CHECK-NEXT: t.vhd:678..686: error[DT0302]: the bounds of a discrete range must have the same discrete type, and the left bound is of type integer and the right bound of type universal_real (LRM 5.3.2.2)
-- CHECK-NEXT: t.vhd:728..729: error[DT0302]: expression of type universal_integer where type color is required
-- CHECK-NEXT: t.vhd:54..59: note: required type declared here
-- CHECK-NEXT: t.vhd:764..776: error[DT0308]: a discrete range must be of a discrete type, not physical
-- CHECK-NEXT: t.vhd:811..823: error[DT0302]: the bounds of a discrete range must have the same discrete type, and the left bound is of type a string literal and the right bound of type a string literal (LRM 5.3.2.2)
-- CHECK-NEXT: t.vhd:858..864: error[DT0206]: nosuch is not declared
-- CHECK-NOT: error
-- CHECK-NOT: warning
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  type color is (red, green, blue);
  type rec is record n : natural; c : color; end record;
  constant r : rec := (0, red);
  constant v : bit_vector(0 to 3) := "0000";
  signal n : integer;
  signal b : bit;
  type t1 is array (0 to '1') of bit;
  type t2 is array (0 to true) of bit;
  type t3 is array (r.n to r.c) of bit;
  type t4 is array (0 to v) of bit;
begin
  g1 : for i in 0 to '1' generate end generate;
  g2 : for i in r.n to r.c generate end generate;
  process
  begin
    for i in 0 to '1' loop null; end loop;
    for i in n to b loop null; end loop;
    for i in b downto n + 1 loop null; end loop;
    for i in n to 1.5 loop null; end loop;
    for i in red to 2 loop null; end loop;
    for i in 1 ns to 2 ns loop null; end loop;
    for i in "00" to "11" loop null; end loop;
    for i in nosuch to '1' loop null; end loop;
    wait;
  end process;
end architecture;
