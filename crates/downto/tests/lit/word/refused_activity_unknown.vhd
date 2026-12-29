-- What the design does not know can read the activity of every signal that is
-- visible there: those of the unit with their nets, and those of packages. Their
-- drivers are refused, those of a unit that knows all it has are not. A subtype
-- or value that is not known and is evaluated once, by elaboration, reads none
-- (WS-2, LRM 14.7.3.1, 14.7.4, 16.2.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.callee(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of s
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know subprogram count_bit
-- CHECK-NEXT: without item: c
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of b: unknown; unresolved
-- CHECK-NEXT: sources of c: process 1, unknown; unresolved
-- CHECK-NEXT: sources of s: process 0, unknown; unresolved
-- CHECK: unit 1: work.named(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of s
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of o
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know a name of the sensitivity clause
-- CHECK-NEXT: without item: c
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of b: unknown; unresolved
-- CHECK-NEXT: sources of o: process 1, unknown; unresolved
-- CHECK-NEXT: sources of c: process 2, unknown; unresolved
-- CHECK-NEXT: sources of s: process 0, unknown; unresolved
-- CHECK: unit 2: work.stated(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of s
-- CHECK-NEXT: without item: s
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: the design does not know the value assigned
-- CHECK-NEXT: without item: mn
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of s: process 0, unknown; unresolved
-- CHECK-NEXT: sources of mn: process 1, unknown; unresolved
-- CHECK: unit 3: work.below(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design reads the activity of o
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: sources of o: process 0; unresolved
-- CHECK: unit 4: work.parts(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: no items
-- CHECK-NEXT: sources of y: instance 0 connection 1; unresolved
-- CHECK-NEXT: sources of z: instance 0 connection 2; unresolved
-- CHECK: unit 5: work.clean(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (activity) at t.vhd:{{[0-9.]+}}: the design has something it does not know, which can read the activity of work.p.common
-- CHECK-NEXT: without item: work.p.common
-- CHECK-NEXT: sources of s: item 0; unresolved
-- CHECK-NEXT: sources of work.p.common: process 1; unresolved
-- CHECK: unit 6: work.top(rtl)
-- CHECK: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign s : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: sources of a: unknown; unresolved
-- CHECK-NEXT: sources of b: unknown; unresolved
-- CHECK-NEXT: sources of o: instance 1 connection 2, unknown; unresolved
-- CHECK-NEXT: sources of v: unknown; unresolved
-- CHECK-NEXT: sources of s: item 0, unknown; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: the design has something it does not know, which can read the activity of s (in work.callee(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: subprogram count_bit is an instance of a generic subprogram, which is not lowered (in work.callee(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of c has no item: the design does not know subprogram count_bit (in work.callee(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: subprogram count_bit is an instance of a generic subprogram, which is not lowered (in work.callee(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: the design has something it does not know, which can read the activity of s (in work.named(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of o has no item: the design has something it does not know, which can read the activity of o (in work.named(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a name of the sensitivity clause is not evaluated (object) (in work.named(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of c has no item: the design does not know a name of the sensitivity clause (in work.named(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: a name of the sensitivity clause is not evaluated (object) (in work.named(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of s has no item: the design has something it does not know, which can read the activity of s (in work.stated(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is an aggregate of several dimensions, which is not lowered (in work.stated(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of mn has no item: the design does not know the value assigned (in work.stated(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: note: DT0600: the value assigned is an aggregate of several dimensions, which is not lowered (in work.stated(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of o has no item: the design reads the activity of o (in work.below(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0717]: the driver of work.p.common has no item: the design has something it does not know, which can read the activity of work.p.common (in work.clean(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: an index range of port v is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(rtl))
-- FILE: t.vhd
package p is
  signal common : bit;
end package;
-- The callee of a call.
entity callee is
  generic (n : integer := 2);
  port (a, b : in bit; c : out integer);
end entity;
architecture rtl of callee is
  signal s : bit;
  procedure count generic (type t) parameter (signal x : in t; variable k : inout integer) is
  begin
    if x'active then k := k + 1; end if;
  end procedure;
  procedure count_bit is new count generic map (t => bit);
begin
  s <= a when n = 2 else b;
  process (b) variable k : integer := 0; begin count_bit(s, k); c <= k; end process;
end architecture;
-- A name in a statement.
entity named is
  generic (n : integer := 2);
  port (a, b : in bit; o : out bit; c : out integer);
end entity;
architecture rtl of named is
  signal s : bit;
  alias t is s'transaction;
begin
  s <= a when n = 2 else b;
  o <= a;
  process variable k : integer := 0; begin wait on t; k := k + 1; c <= k; end process;
end architecture;
-- A value in a statement that is unknown.
entity stated is
  port (a : in bit);
end entity;
architecture rtl of stated is
  signal s : bit;
  type matrix is array (0 to 1, 0 to 1) of boolean;
  signal mn : matrix;
begin
  s <= a;
  process (a) begin mn <= ((s'active, true), (false, false)); end process;
end architecture;
-- The net of a port associated by its parts, which is known.
entity below is
  port (i : in bit; o : out bit_vector(1 downto 0));
end entity;
architecture rtl of below is
begin
  o <= i & i;
end architecture;
entity parts is
  port (a : in bit);
end entity;
architecture rtl of parts is
  signal y, z : bit;
begin
  x : entity work.below port map (i => a, o(1) => y, o(0) => z);
  process (y'transaction) begin end process;
end architecture;
entity clean is
  port (a : in bit);
end entity;
architecture rtl of clean is
  signal s : bit;
begin
  s <= a;
  work.p.common <= a;
end architecture;
use work.p.all;
entity top is
  port (a, b : in bit; o : out bit; v : in bit_vector);
end entity;
architecture rtl of top is
  signal s : bit;
begin
  s <= a;
  u0 : entity work.callee port map (a, b, open);
  u1 : entity work.named port map (a, b, o, open);
  u2 : entity work.stated port map (a);
  u4 : entity work.parts port map (a);
  u5 : entity work.clean port map (a);
end architecture;
