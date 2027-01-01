-- The type of a signal that has a generic type of its design entity is the actual
-- of that type, by whatever name. How one of another unit is resolved is unknown,
-- as the indication of its declaration names the generic type (DS-5, DS-12, LRM
-- 6.5.3, 8.7).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: port i : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal v : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal w : type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0: assignment on s at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: v <= s
-- CHECK-NEXT: process in block 0: assignment on i at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: w <= i
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: port i : in type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal s : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal v : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal w : type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0: assignment on s at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: v <= s
-- CHECK-NEXT: process in block 0: assignment on i at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: w <= i
-- CHECK: unit 2: work.top(rtl)
-- CHECK: unknown 0: how the target is resolved: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: how the target is resolved is not evaluated (typing) (in work.top(rtl))
-- CHECK-NEXT: unknown 1: how the target is resolved: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: how the target is resolved is not evaluated (typing) (in work.top(rtl))
-- CHECK-NEXT: unknown 2: how a name of the sensitivity list is resolved: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: how a name of the sensitivity list is resolved is not evaluated (typing) (in work.top(rtl))
-- CHECK-NEXT: unknown 3: how a name of the sensitivity list is resolved: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: how a name of the sensitivity list is resolved is not evaluated (typing) (in work.top(rtl))
-- CHECK-NEXT: port c : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port e : in type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port x : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port y : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 :top:u:s : type 3, resolution unknown 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 :top:w:s : type 2, resolution unknown 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 2 :top:u:v : type 3, resolution unknown 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 3 :top:w:v : type 2, resolution unknown 3 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: instance u in block 0: unit 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => d
-- CHECK-NEXT: instance w in block 0: unit 1 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port 0 => e
-- CHECK-NEXT: process in block 0: assignment on d at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 0 <= d
-- CHECK-NEXT: process in block 0: assignment on e at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: global 1 <= e
-- CHECK-NEXT: process in block 0: assignment on global 2 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: x <= global 2
-- CHECK-NEXT: process in block 0: assignment on global 3 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: y <= global 3
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: how the target is resolved is not evaluated (typing) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: how the target is resolved is not evaluated (typing) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: how a name of the sensitivity list is resolved is not evaluated (typing) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: how a name of the sensitivity list is resolved is not evaluated (typing) (in work.top(rtl))
-- FILE: t.vhd
entity leaf is
  generic (type t);
  port (i : in t);
end entity;
architecture rtl of leaf is
  signal s : t;
  signal v, w : t;
begin
  v <= << signal s : t >>;
  << signal w : t >> <= i;
end architecture;
entity top is
  port (c : in bit; d : in bit; e : in bit_vector(1 downto 0); x : out bit; y : out bit_vector(1 downto 0));
end entity;
architecture rtl of top is
  subtype pair is bit_vector(1 downto 0);
begin
  u : entity work.leaf generic map (t => bit) port map (d);
  w : entity work.leaf generic map (t => pair) port map (e);
  << signal u.s : bit >> <= d;
  << signal w.s : pair >> <= e;
  x <= << signal u.v : bit >>;
  y <= << signal w.v : bit_vector(1 downto 0) >>;
end architecture;
