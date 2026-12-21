-- An element of an aggregate target whose choice is a discrete range is
-- of the type of the aggregate (LRM 10.6.2.1); both reference tools reject
-- an element of the element type.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 106..112 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 106..107 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 111..112 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 127..140 (0 to 1 => x) : std.standard.bit_vector
-- CHECK-NEXT: 128..134 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 128..129 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 133..134 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 138..139 x : error
-- CHECK-NEXT: 144..145 w : std.standard.bit_vector
-- CHECK-NEXT: t.vhd:138..139: error[DT0321]: an element of an aggregate target with a discrete range choice must be of the type of the aggregate
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
begin
  process
    variable x : bit;
    variable w : bit_vector(0 to 1);
  begin
    (0 to 1 => x) := w;
    wait;
  end process;
end;
