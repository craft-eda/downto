-- An aggregate with others as the default of a subprogram parameter of a
-- fully constrained subtype is accepted, a deliberate deviation recorded
-- in decision 0020: items b and c of LRM 9.3.3.3 name only port and generic
-- defaults, while 9.3.4 and 10.7 make the default the actual under item a.
-- Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 43..49 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 43..44 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 48..49 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 54..69 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 65..68 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 125..131 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 125..126 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 130..131 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 136..151 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 147..150 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 196..197 q : procedure via work.p.q
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  procedure q (v : bit_vector(0 to 3) := (others => '0'));
end;
package body p is
  procedure q (v : bit_vector(0 to 3) := (others => '0')) is begin end;
  procedure r is
  begin
    q;
  end;
end;
