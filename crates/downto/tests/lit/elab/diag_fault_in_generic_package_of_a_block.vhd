-- A generic package declared in an architecture that nothing instantiates
-- elaborates none of its declarations (LRM 14.4.2.9), so its fault is a
-- warning. The one that i and j instantiate reports an error at each.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant c : integer = 3
-- CHECK-NEXT: t.vhd:125..137: warning[DT0402]: division by zero; each instance of the generic package that declares this has this error (LRM 14.4.2.9)
-- CHECK-NEXT: t.vhd:224..236: warning[DT0402]: division by zero; each instance of the generic package that declares this has this error (LRM 14.4.2.9)
-- CHECK-NEXT: t.vhd:303..304: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:224..236: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:346..347: error[DT0402]: division by zero
-- CHECK-NEXT: t.vhd:224..236: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is end entity;
architecture a of top is
  package never is
    generic (v : integer);
    constant z : integer := 10 / (5 - 5);
  end package;
  package h is
    generic (v : integer);
    constant z : integer := 10 / (5 - 5);
    constant y : integer := v;
  end package;
  package i is new h generic map (v => 1);
  package j is new h generic map (v => 2);
  constant c : integer := i.y + j.y;
begin
end architecture;
