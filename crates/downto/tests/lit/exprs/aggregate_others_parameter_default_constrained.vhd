-- An aggregate with others in the default of a parameter of a fully
-- constrained array subtype, enclosed in parentheses or not, takes the index
-- range of that subtype: no context of LRM 9.3.3.3 names such a default, which
-- leaves the case open, so it is accepted. An aggregate without others needs
-- no context.
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.pd package t.vhd
-- CHECK-NEXT:   43..53 7 downto 0 : std.standard.integer range
-- CHECK-NEXT:   43..44 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   52..53 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   83..98 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   94..97 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   129..146 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   130..145 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   141..144 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   182..197 (1 to 2 => '0') : std.standard.bit_vector
-- CHECK-NEXT:   183..189 1 to 2 : std.standard.integer range
-- CHECK-NEXT:   183..184 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   188..189 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   193..196 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: work.pd package body t.vhd
-- CHECK-NEXT:   252..267 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   263..266 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   315..332 ((others => '0')) : std.standard.bit_vector
-- CHECK-NEXT:   316..331 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT:   327..330 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT:   385..400 (1 to 2 => '0') : std.standard.bit_vector
-- CHECK-NEXT:   386..392 1 to 2 : std.standard.integer range
-- CHECK-NEXT:   386..387 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   391..392 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   396..399 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pd is
  subtype word is bit_vector(7 downto 0);
  procedure k (x : word := (others => '0'));
  procedure kp (x : word := ((others => '0')));
  procedure u (x : bit_vector := (1 to 2 => '0'));
end;

package body pd is
  procedure k (x : word := (others => '0')) is
  begin
  end;
  procedure kp (x : word := ((others => '0'))) is
  begin
  end;
  procedure u (x : bit_vector := (1 to 2 => '0')) is
  begin
  end;
end;
