-- A generate index of an external name is not known where it is a character literal
-- or a literal that is overloaded, by itself. One that is qualified or has one
-- meaning is (DS-5, DS-12, LRM 8.7, 9.3.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: block 1 g in 0: for generate, k : type 0 = red at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 2 g in 0: for generate, k : type 0 = 'a' at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 3 g in 0: for generate, k : type 0 = green at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 4 c in 0: for generate, k : type 2 = 'a' at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: block 5 c in 0: for generate, k : type 2 = 'b' at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: the target: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the target is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the target: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the target is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the target: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the target is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:g('a'):s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:u:g(green):s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 2 :top:u:c('b'):s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0: assignment on d at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: unknown 0 <= d
-- CHECK-NEXT: process in block 0: assignment on d at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 <= d
-- CHECK-NEXT: process in block 0: assignment on d at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: unknown 1 <= d
-- CHECK-NEXT: process in block 0: assignment on d at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 <= d
-- CHECK-NEXT: process in block 0: assignment on d at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: unknown 2 <= d
-- CHECK-NEXT: process in block 0: assignment on d at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 2 <= d
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name whose object is not known (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name whose object is not known (in work.top(rtl))
-- FILE: t.vhd
package p is
  type e is (red, 'a', green);
  type f is (red, 'a', blue);
end package;
use work.p.all;
entity leaf is
end entity;
architecture rtl of leaf is
begin
  g : for k in e generate
    signal s : bit;
  begin
  end generate;
  c : for k in character range 'a' to 'b' generate
    signal s : bit;
  begin
  end generate;
end architecture;
use work.p.all;
entity top is
  port (d : in bit);
end entity;
architecture rtl of top is
begin
  u : entity work.leaf;
  << signal u.g('a').s : bit >> <= d;
  << signal u.g(e'('a')).s : bit >> <= d;
  << signal u.g(red).s : bit >> <= d;
  << signal u.g(green).s : bit >> <= d;
  << signal u.c('a').s : bit >> <= d;
  << signal u.c(character'('b')).s : bit >> <= d;
end architecture;
