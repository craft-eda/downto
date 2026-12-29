-- The statements of an architecture with the attribute FOREIGN are not elaborated
-- (LRM 14.5.1), and those of the units only below it are not either. What runs in
-- their place can read the activity of every signal of the design (LRM 20.5), on
-- a port of it or not, so no driver has an item (WS-2, WS-12, LRM 16.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.both(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: what has the attribute FOREIGN can read the activity of o (LRM 20.5, 21.3.2.5)
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: sources of o: process 0; unresolved
-- CHECK: unit 1: work.only(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the unit is only below architectures with the attribute FOREIGN, whose statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the unit is only below architectures with the attribute FOREIGN, whose statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: sources of p: unknown; unresolved
-- CHECK-NEXT: sources of o: process 1, unknown; unresolved
-- CHECK-NEXT: sources of s: process 0, unknown; unresolved
-- CHECK: unit 2: work.model(c)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: sources of p: unknown; unresolved
-- CHECK-NEXT: sources of o: process 1, unknown; unresolved
-- CHECK-NEXT: sources of s: process 2, unknown; unresolved
-- CHECK-NEXT: sources of t: process 3, unknown; unresolved
-- CHECK: unit 3: work.named(c)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: what has the attribute FOREIGN can read the activity of o (LRM 20.5, 21.3.2.5)
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: sources of o: process 0; unresolved
-- CHECK: unit 4: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: what has the attribute FOREIGN can read the activity of x (LRM 20.5, 21.3.2.5)
-- CHECK-NEXT: without item: x
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: what has the attribute FOREIGN can read the activity of y (LRM 20.5, 21.3.2.5)
-- CHECK-NEXT: without item: y
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: what has the attribute FOREIGN can read the activity of work.p.common (LRM 20.5, 21.3.2.5)
-- CHECK-NEXT: without item: work.p.common
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: what has the attribute FOREIGN can read the activity of s (LRM 20.5, 21.3.2.5)
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: what has the attribute FOREIGN can read the activity of t (LRM 20.5, 21.3.2.5)
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: what has the attribute FOREIGN can read the activity of v (LRM 20.5, 21.3.2.5)
-- CHECK-NEXT: without item: v
-- CHECK-NEXT: sources of z: instance 1 connection 1; unresolved
-- CHECK-NEXT: sources of s: process 3; unresolved
-- CHECK-NEXT: sources of t: process 4; unresolved
-- CHECK-NEXT: sources of u: instance 2 connection 1; unresolved
-- CHECK-NEXT: sources of v: process 5; unresolved
-- CHECK-NEXT: sources of w: instance 0 connection 1; unresolved
-- CHECK-NEXT: sources of x: process 0; unresolved
-- CHECK-NEXT: sources of y: process 1; unresolved
-- CHECK-NEXT: sources of work.p.common: process 2; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of o has no item: what has the attribute FOREIGN can read the activity of o (LRM 20.5, 21.3.2.5) (in work.both(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of s has no item: the unit is only below architectures with the attribute FOREIGN, whose statements are not elaborated (LRM 14.5.1) (in work.only(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of o has no item: the unit is only below architectures with the attribute FOREIGN, whose statements are not elaborated (LRM 14.5.1) (in work.only(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the process has no items: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1) (in work.model(c))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of o has no item: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1) (in work.model(c))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of s has no item: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1) (in work.model(c))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of t has no item: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1) (in work.model(c))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of o has no item: what has the attribute FOREIGN can read the activity of o (LRM 20.5, 21.3.2.5) (in work.named(c))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of x has no item: what has the attribute FOREIGN can read the activity of x (LRM 20.5, 21.3.2.5) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of y has no item: what has the attribute FOREIGN can read the activity of y (LRM 20.5, 21.3.2.5) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of work.p.common has no item: what has the attribute FOREIGN can read the activity of work.p.common (LRM 20.5, 21.3.2.5) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: what has the attribute FOREIGN can read the activity of s (LRM 20.5, 21.3.2.5) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of t has no item: what has the attribute FOREIGN can read the activity of t (LRM 20.5, 21.3.2.5) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of v has no item: what has the attribute FOREIGN can read the activity of v (LRM 20.5, 21.3.2.5) (in work.top(rtl))
-- FILE: t.vhd
package p is
  signal common : bit;
end package;
entity both is port (p : in bit; o : out bit); end entity;
architecture rtl of both is
begin
  o <= p;
end architecture;
entity only is port (p : in bit; o : out bit); end entity;
architecture rtl of only is
  signal s : bit;
begin
  s <= p;
  o <= s;
end architecture;
use work.p.all;
entity model is
  port (p : in bit; o : out bit);
begin
  assert p = '0';
end entity;
architecture c of model is
  attribute foreign of c : architecture is "lib model";
  signal s, t : bit;
  alias far is <<signal .top.x : bit>>;
begin
  o <= not p;
  postponed s <= common;
  process (p) begin t <= p; end process;
  x : entity work.both port map (p, open);
  y : entity work.only port map (p, open);
end architecture;
-- An attribute of the user with this name says nothing.
entity named is port (p : in bit; o : out bit); end entity;
architecture c of named is
  attribute foreign : string;
  attribute foreign of c : architecture is "lib named";
begin
  o <= not p;
end architecture;
entity top is
  generic (g : integer := 2);
  port (a, c : in bit; z : out bit);
end entity;
architecture rtl of top is
  signal s, t, u, v, w, x, y : bit;
begin
  x <= a when g = 2 else c;
  y <= a when g = 2 else c;
  work.p.common <= a;
  s <= a;
  t <= a;
  m : entity work.model port map (s, w);
  n : entity work.named port map (t, z);
  b : entity work.both port map (t, u);
  v <= w;
end architecture;
