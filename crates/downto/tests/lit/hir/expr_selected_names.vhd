-- Selected names keep prefix and suffix; .all is an explicit dereference.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := lib.pkg.c
-- CHECK-NEXT: 1 constant b : (subtype integer) := r.field
-- CHECK-NEXT: 2 constant c : (subtype integer) := ptr.all
-- CHECK-NEXT: 3 constant d : (subtype integer) := ptr.all.x
-- CHECK-NEXT: 4 constant e : (subtype integer) := (apply pkg."+" 1 2)
-- CHECK-NEXT: 5 constant f : (subtype character) := pkg.'a'
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := lib.pkg.c;
  constant b : integer := r.field;
  constant c : integer := ptr.all;
  constant d : integer := ptr.all.x;
  constant e : integer := pkg."+"(1, 2);
  constant f : character := pkg.'a';
end package;
