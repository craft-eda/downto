-- Each element of an aggregate target is a name (LRM 10.6.2.1); both
-- reference tools reject a literal.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 106..112 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 106..107 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 111..112 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 127..135 (x, '0') : std.standard.bit_vector
-- CHECK-NEXT: 128..129 x : std.standard.bit
-- CHECK-NEXT: 131..134 '0' : error
-- CHECK-NEXT: 139..140 w : std.standard.bit_vector
-- CHECK-NEXT: t.vhd:131..134: error[DT0321]: an element of an aggregate target must be a variable name
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is end;
architecture a of e is
begin
  process
    variable x : bit;
    variable w : bit_vector(0 to 1);
  begin
    (x, '0') := w;
    wait;
  end process;
end;
