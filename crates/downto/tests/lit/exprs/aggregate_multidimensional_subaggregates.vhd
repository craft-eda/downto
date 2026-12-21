-- The associations of a two-dimensional aggregate are subaggregates of the
-- second index, or string literals in their place for an array of a
-- character type (LRM 9.3.3.3). Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 35..41 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 35..36 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 40..41 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 43..49 0 to 2 : std.standard.integer range
-- CHECK-NEXT: 43..44 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 48..49 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 83..107 ("010", ('1', '0', '1')) : work.p.grid
-- CHECK-NEXT: 84..89 "010" : work.p.grid subaggregate
-- CHECK-NEXT: 91..106 ('1', '0', '1') : work.p.grid subaggregate
-- CHECK-NEXT: 92..95 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 97..100 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 102..105 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 133..167 (0 => (others => '0'), 1 => "111") : work.p.grid
-- CHECK-NEXT: 134..135 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 139..154 (others => '0') : work.p.grid subaggregate
-- CHECK-NEXT: 150..153 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 156..157 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 161..166 "111" : work.p.grid subaggregate
-- CHECK-NEXT: 193..220 (others => (others => '1')) : work.p.grid
-- CHECK-NEXT: 204..219 (others => '1') : work.p.grid subaggregate
-- CHECK-NEXT: 215..218 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type grid is array (0 to 1, 0 to 2) of bit;
  constant g1 : grid := ("010", ('1', '0', '1'));
  constant g2 : grid := (0 => (others => '0'), 1 => "111");
  constant g3 : grid := (others => (others => '1'));
end;
