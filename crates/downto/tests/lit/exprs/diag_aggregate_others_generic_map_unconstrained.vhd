-- In the generic map of a package or subprogram instantiation, an
-- aggregate with others, enclosed in parentheses or not, needs a formal
-- generic constant declared of a fully constrained array subtype (LRM
-- 9.3.3.3 a); for one that is not, it is DT0319.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT: work.ip1 package instance t.vhd
-- CHECK-NEXT:   92..107 (others => '0') : error
-- CHECK-NEXT:   103..106 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: work.ip2 package instance t.vhd
-- CHECK-NEXT:   155..172 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   156..171 (others => '0') : error
-- CHECK-NEXT:   167..170 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: work.ip3 package t.vhd
-- CHECK-NEXT:   415..434 (((others => '1'))) : std.standard.bit_vector
-- CHECK-NEXT:   416..433 ((others => '1')) : std.standard.bit_vector
-- CHECK-NEXT:   417..432 (others => '1') : error
-- CHECK-NEXT:   428..431 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT:   486..501 (others => 'a') : error
-- CHECK-NEXT:   497..500 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT: work.sp package t.vhd
-- CHECK-NEXT: work.sp package body t.vhd
-- CHECK-NEXT: t.vhd:92..107: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:156..171: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:417..432: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:486..501: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (g : bit_vector);
end;
package ip1 is new work.gp generic map (g => (others => '0'));
package ip2 is new work.gp generic map (g => ((others => '0')));
package sp is
  procedure p generic (h : string) parameter (x : integer);
end;
package body sp is
  procedure p generic (h : string) parameter (x : integer) is begin end;
end;
package ip3 is
  package inner is new work.gp generic map (g => (((others => '1'))));
  procedure q is new work.sp.p generic map (h => (others => 'a'));
end;
