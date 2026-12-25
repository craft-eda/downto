-- Packages whose declarations instantiate each other depend on each other
-- (LRM 13.5), which is reported once and not as the deviation DT0916 too.
-- Where one of the instantiations stands in a body, the units can be
-- analysed, and both instantiations are DT0916 (LRM 4.9).
-- RUN: not downto bind --strict t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:62..63: error[DT0211]: circular dependency: work.a -> work.b -> work.a
-- CHECK-NEXT: t.vhd:260..261: error[DT0916]: package work.d is instantiated inside package work.c, and its instances hold instances of package work.c in turn, so no package is equivalent to this instance (LRM 4.9)
-- CHECK-NEXT: t.vhd:390..391: error[DT0916]: package work.c is instantiated inside package work.d, and its instances hold instances of package work.d in turn, so no package is equivalent to this instance (LRM 4.9)
-- CHECK-NOT: error
-- FILE: t.vhd
package a is
  generic (k : integer);
  package i is new work.b generic map (k => 1);
end package;
package b is
  generic (k : integer);
  package i is new work.a generic map (k => 1);
end package;
package c is
  generic (k : integer);
  package i is new work.d generic map (k => 1);
end package;
package d is
  generic (k : integer);
end package;
package body d is
  package i is new work.c generic map (k => 1);
end package body;
