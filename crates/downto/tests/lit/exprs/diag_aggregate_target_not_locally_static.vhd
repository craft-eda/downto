-- Each element of an aggregate target is a locally static name (LRM
-- 10.6.2.1), and an index that is a variable is not locally static (LRM
-- 8.1); both reference tools reject it.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 84..90 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 84..85 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 89..90 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 143..144 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 174..180 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 174..175 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 179..180 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 195..204 (v(i), x) : std.standard.bit_vector
-- CHECK-NEXT: 196..200 v(i) : error
-- CHECK-NEXT: 196..197 v : std.standard.bit_vector
-- CHECK-NEXT: 198..199 i : std.standard.integer
-- CHECK-NEXT: 202..203 x : std.standard.bit
-- CHECK-NEXT: 208..209 w : std.standard.bit_vector
-- CHECK-NEXT: t.vhd:196..200: error[DT0321]: an element of an aggregate target must be a locally static name, and the variable i is not locally static
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
begin
  process
    variable v : bit_vector(0 to 3);
    variable x : bit;
    variable i : natural := 0;
    variable w : bit_vector(0 to 1);
  begin
    (v(i), x) := w;
    wait;
  end process;
end;
