-- The twin: formal generic constants of fully constrained array subtypes
-- take aggregates with others in the generic maps of instantiations (LRM
-- 9.3.3.3 a); in parentheses they are the deviation DT0906 under --strict.
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT:   40..46 0 to 3 : std.standard.integer range
-- CHECK-NEXT:   40..41 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   45..46 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.ip1 package instance t.vhd
-- CHECK-NEXT:   100..115 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   111..114 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: work.ip2 package instance t.vhd
-- CHECK-NEXT:   163..180 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   164..179 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   175..178 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: work.ip3 package t.vhd
-- CHECK-NEXT:   439..458 (((others => '1'))) : std.standard.bit_vector
-- CHECK-NEXT:   440..457 ((others => '1')) : std.standard.bit_vector
-- CHECK-NEXT:   441..456 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT:   452..455 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT:   510..525 (others => 'a') : std.standard.string
-- CHECK-NEXT:   521..524 'a' : std.standard.character via std.standard.'a'
-- CHECK-NEXT: work.sp package t.vhd
-- CHECK-NEXT:   231..237 1 to 2 : std.standard.integer range
-- CHECK-NEXT:   231..232 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   236..237 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.sp package body t.vhd
-- CHECK-NEXT:   323..329 1 to 2 : std.standard.integer range
-- CHECK-NEXT:   323..324 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   328..329 2 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (g : bit_vector(0 to 3));
end;
package ip1 is new work.gp generic map (g => (others => '0'));
package ip2 is new work.gp generic map (g => ((others => '0')));
package sp is
  procedure p generic (h : string(1 to 2)) parameter (x : integer);
end;
package body sp is
  procedure p generic (h : string(1 to 2)) parameter (x : integer) is begin end;
end;
package ip3 is
  package inner is new work.gp generic map (g => (((others => '1'))));
  procedure q is new work.sp.p generic map (h => (others => 'a'));
end;
