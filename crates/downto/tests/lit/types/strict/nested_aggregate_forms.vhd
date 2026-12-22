-- By default the aggregate forms of DT0900 and DT0901 are accepted
-- silently: a positional aggregate element of an array of composites, and
-- an aggregate with others as the value of an element association, are
-- typed as elements and reported only under --strict.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: constant work.p.m : work.p.mem
-- CHECK-NEXT: constant work.p.m1 : work.p.mem
-- CHECK-NEXT: constant work.p.m2 : work.p.mem
-- CHECK-NEXT: constant work.p.r : work.p.pair
-- CHECK-NEXT: constant work.p.rs : work.p.pairs
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type mem is array (0 to 1) of bit_vector(0 to 3);
  type pair is record
    a : integer;
    b : bit_vector(0 to 1);
  end record;
  type pairs is array (0 to 1) of pair;
  constant m : mem := (('0', '1', '0', '1'), x"A");
  constant m1 : mem := (others => (others => '1'));
  constant m2 : mem := (0 => (others => '0'), 1 => x"2");
  constant r : pair := (a => 1, b => (others => '0'));
  constant rs : pairs := ((1, "00"), (a => 2, b => "01"));
end;
