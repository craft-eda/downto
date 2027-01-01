-- The order in which a resolution function of the user has the values of the
-- sources is not defined, and the sources of a signal are in two units where
-- one of them is by an external name. Such a signal is refused (WS-10, WS-12,
-- LRM 4.6, 8.7).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 1, resolved by work.pk.any_of[work.pk.val_vector return work.pk.val] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal t : type 1, resolved by work.pk.any_of[work.pk.val_vector return work.pk.val] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: i
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign t : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: i
-- CHECK-NEXT: sources of s: item 0, external in :top:u by :top; refused
-- CHECK-NEXT: sources of t: item 1; by work.pk.any_of[work.pk.val_vector return work.pk.val]
-- CHECK-NEXT: 0: '0', '0' 'x' to 0, '1' to 1
-- CHECK-NEXT: 1: '1'
-- CHECK-NEXT: signal s: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.pk.any_of[work.pk.val_vector return work.pk.val], and an external name of another instance is a source of it
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:s : type 1, resolved by work.pk.any_of[work.pk.val_vector return work.pk.val] at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign :top:u:s : type 1, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: sources of :top:u:s: item 0; refused
-- CHECK-NEXT: signal :top:u:s: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.pk.any_of[work.pk.val_vector return work.pk.val], and other units can have sources of it
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0718]: signal s is refused: it is resolved by work.pk.any_of[work.pk.val_vector return work.pk.val], and an external name of another instance is a source of it (in work.leaf(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0718]: signal :top:u:s is refused: it is resolved by work.pk.any_of[work.pk.val_vector return work.pk.val], and other units can have sources of it (in work.top(rtl))
-- FILE: t.vhd
package pk is
  type val is ('0', '1', 'x');
  type val_vector is array (natural range <>) of val;
  function any_of (v : val_vector) return val;
  subtype res is any_of val;
end package;
package body pk is
  function any_of (v : val_vector) return val is
    variable r : val := '0';
  begin
    for i in v'range loop
      if v(i) = '1' then r := '1'; end if;
    end loop;
    return r;
  end function;
end package body;
use work.pk.all;
entity leaf is
  port (i : in val);
end entity;
architecture rtl of leaf is
  signal s, t : res;
begin
  s <= i;
  t <= i;
end architecture;
use work.pk.all;
entity top is
  port (d : in val);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf port map (d);
  << signal u.s : res >> <= d;
end architecture;
