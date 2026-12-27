-- The statements of an architecture with the attribute FOREIGN are not elaborated
-- (LRM 14.5.1), and those of the units below it are not either. A signal that is
-- connected to a port of it can have its activity read outside VHDL. A unit that
-- is instantiated elsewhere too has its items (WS-2, WS-12, LRM 16.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.both(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign o : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: p
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK: unit 1: work.only(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the unit is only below architectures with the attribute FOREIGN, whose statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the unit is only below architectures with the attribute FOREIGN, whose statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK: unit 2: work.model(c)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (foreign) at t.vhd:{{[0-9.]+}}: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1)
-- CHECK-NEXT: without item: t
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK: unit 3: work.named(c)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign o : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (not p)
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK: unit 4: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of s
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign t : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign v : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: w
-- CHECK-NEXT: not yet emitted: sources of signals (WS-10)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of s has no item: the unit is only below architectures with the attribute FOREIGN, whose statements are not elaborated (LRM 14.5.1) (in work.only(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of o has no item: the unit is only below architectures with the attribute FOREIGN, whose statements are not elaborated (LRM 14.5.1) (in work.only(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the process has no items: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1) (in work.model(c))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of o has no item: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1) (in work.model(c))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of s has no item: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1) (in work.model(c))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0702]: the driver of t has no item: the architecture has the attribute FOREIGN, so its statements are not elaborated (LRM 14.5.1) (in work.model(c))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: the design has something it does not know, which can read the activity of s (in work.top(rtl))
-- FILE: t.vhd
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
entity model is
  port (p : in bit; o : out bit);
begin
  assert p = '0';
end entity;
architecture c of model is
  attribute foreign of c : architecture is "lib model";
  signal s, t : bit;
begin
  o <= not p;
  postponed s <= p;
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
  port (a : in bit; z : out bit);
end entity;
architecture rtl of top is
  signal s, t, u, v, w : bit;
begin
  s <= a;
  t <= a;
  m : entity work.model port map (s, w);
  n : entity work.named port map (t, z);
  b : entity work.both port map (t, u);
  v <= w;
end architecture;
