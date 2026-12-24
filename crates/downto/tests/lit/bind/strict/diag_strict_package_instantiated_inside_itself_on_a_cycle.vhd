-- A package instantiated inside itself is DT0218 alone, also where it lies on
-- a cycle of instantiations (LRM 4.9): only the instances of the other
-- packages of the cycle are the deviation DT0916, not one of a package
-- outside it.
-- RUN: not downto bind --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:199..200: error[DT0916]: package work.b is instantiated inside package work.a, and its instances hold instances of package work.a in turn, so no package is equivalent to this instance (LRM 4.9)
-- CHECK-NEXT: t.vhd:247..248: error[DT0218]: package work.a is instantiated inside itself: in the instance its name denotes the instance, not an uninstantiated package (LRM 4.9)
-- CHECK-NEXT: t.vhd:383..384: error[DT0916]: package work.a is instantiated inside package work.b, and its instances hold instances of package work.b in turn, so no package is equivalent to this instance (LRM 4.9)
-- CHECK-NOT: error
-- FILE: t.vhd
package a is
  generic (k : integer);
end package;
package b is
  generic (k : integer);
end package;
package plain is
  generic (k : integer);
end package;
package body a is
  package i is new work.b generic map (k => 1);
  package j is new work.a generic map (k => 1);
  package o is new work.plain generic map (k => 1);
end package body;
package body b is
  package i is new work.a generic map (k => 1);
end package body;
