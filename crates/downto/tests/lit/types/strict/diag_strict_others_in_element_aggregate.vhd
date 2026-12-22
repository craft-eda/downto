-- Under --strict, an aggregate with others as the value of an element
-- association of another aggregate, of an array or of a record, is DT0901:
-- it stands in none of the contexts LRM 9.3.3.3 lists, and only a
-- subaggregate of a multidimensional array is one. One that is also a
-- positional element of an array of composites is DT0900 as well.
-- RUN: not downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: constant work.p.m1 : work.p.mem
-- CHECK-NEXT: constant work.p.m2 : work.p.mem
-- CHECK-NEXT: constant work.p.m3 : work.p.mem
-- CHECK-NEXT: constant work.p.r : work.p.pair
-- CHECK-NEXT: t.vhd:180..195: error[DT0901]: an aggregate with others as the value of an element association of another aggregate is in no context that determines its index range (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:227..242: error[DT0901]: an aggregate with others as the value of an element association of another aggregate is in no context that determines its index range (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:280..295: error[DT0900]: an aggregate given by position or by a discrete range choice in an aggregate of a one-dimensional array of composites may be of the element type or of the type of the outer aggregate, so its type is not determined by its context (LRM 9.3.3.1, 9.3.3.3, 12.5)
-- CHECK-NEXT: t.vhd:280..295: error[DT0901]: an aggregate with others as the value of an element association of another aggregate is in no context that determines its index range (LRM 9.3.3.3)
-- CHECK-NEXT: t.vhd:341..356: error[DT0901]: an aggregate with others as the value of an element association of another aggregate is in no context that determines its index range (LRM 9.3.3.3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type mem is array (0 to 1) of bit_vector(0 to 3);
  type pair is record
    a : integer;
    b : bit_vector(0 to 1);
  end record;
  constant m1 : mem := (others => (others => '1'));
  constant m2 : mem := (0 => (others => '0'), 1 => x"2");
  constant m3 : mem := ((others => '0'), x"A");
  constant r : pair := (a => 1, b => (others => '0'));
end;
