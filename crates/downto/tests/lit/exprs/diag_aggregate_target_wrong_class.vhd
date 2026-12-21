-- Each element of the aggregate target of a variable assignment names a
-- variable (LRM 10.6.2.1); both reference tools reject a signal.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 124..130 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 124..125 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 129..130 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 145..151 (x, s) : std.standard.bit_vector
-- CHECK-NEXT: 146..147 x : std.standard.bit
-- CHECK-NEXT: 149..150 s : error
-- CHECK-NEXT: 155..156 w : std.standard.bit_vector
-- CHECK-NEXT: t.vhd:149..150: error[DT0321]: an element of an aggregate target must be a variable name, and s is a signal
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
  signal s : bit;
begin
  process
    variable x : bit;
    variable w : bit_vector(0 to 1);
  begin
    (x, s) := w;
    wait;
  end process;
end;
