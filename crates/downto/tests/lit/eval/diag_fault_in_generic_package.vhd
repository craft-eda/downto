-- A fault in a declaration of a generic package that no generic decides is met
-- by each instance: only the elaboration of an instance elaborates the
-- declaration (LRM 14.4.2.9). It is a warning where the package is declared,
-- an error at each instantiation, and nothing else for h, which nothing
-- instantiates.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.g package t.vhd
-- CHECK-NEXT:   constant work.g.z : error
-- CHECK-NEXT:   constant work.g.w : deferred (generic)
-- CHECK-NEXT: work.g1 package instance t.vhd
-- CHECK-NEXT: work.g2 package instance t.vhd
-- CHECK-NEXT: work.h package t.vhd
-- CHECK-NEXT:   constant work.h.z : error
-- CHECK-NEXT: t.vhd:64..76: warning[DT0402]: division by zero; each instance of the generic package that declares this has this error (LRM 14.4.2.9)
-- CHECK-NEXT: t.vhd:155..167: warning[DT0402]: division by zero; each instance of the generic package that declares this has this error (LRM 14.4.2.9)
-- CHECK-NEXT: t.vhd:229..235: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:155..167: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:276..282: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:155..167: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package h is
  generic (v : integer);
  constant z : integer := 10 / (5 - 5);
end package;
package g is
  generic (v : integer);
  constant z : integer := 10 / (5 - 5);
  constant w : integer := v;
end package;
package g1 is new work.g generic map (v => 1);
package g2 is new work.g generic map (v => 2);
