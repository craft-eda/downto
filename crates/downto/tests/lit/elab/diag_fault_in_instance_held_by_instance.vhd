-- The elaboration of a package instance elaborates the instances its package
-- declares (LRM 14.4.2.9). bad and lb give v = 0 to an instance h declares, so
-- they are errors, and ok is not. never is not instantiated, so the fault of
-- its instance is a warning.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant c : integer = 5
-- CHECK-NEXT: t.vhd:276..282: warning[DT0402]: division by zero; each instance of the generic package that declares this has this error (LRM 14.4.2.9)
-- CHECK-NEXT: t.vhd:64..70: note: reported here
-- CHECK-NEXT: t.vhd:384..390: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:64..70: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:484..490: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:64..70: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (v : integer);
  constant z : integer := 10 / v;
end package;
package h is
  generic (n : integer);
  package j is new work.g generic map (v => n);
  constant r : integer := j.z;
end package;
package never is
  generic (n : integer);
  package i is new work.g generic map (v => 0);
end package;
package ok is new work.h generic map (n => 2);
package bad is new work.h generic map (n => 0);
entity top is end entity;
architecture a of top is
  package lb is new work.h generic map (n => 0);
  constant c : integer := work.ok.r;
begin
end architecture;
