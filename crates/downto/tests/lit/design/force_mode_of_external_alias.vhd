-- A force or release without a mode is of the driving value where its target
-- is a port of mode out, inout or buffer. An alias of an external name denotes
-- the object that name does, which can be a port, so its mode is not known; one
-- that is written is kept. An alias of a declared signal or of a port has the
-- mode of that (DS-9, DS-12, LRM 6.6.2, 8.7, 10.5.2.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.sub(a)
-- CHECK: unit 1: work.top(rtl)
-- CHECK: unknown 0: what the statement does: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: unknown 1: what the statement does: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: unknown 2: what the statement does: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: unknown 3: what the statement does: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: unknown 4: what the statement does: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: unknown 5: the target: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the target is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: unknown 6: the target: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the target is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: port p : out type 0, unresolved at
-- CHECK-NEXT: port r : in type 0, unresolved at
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: signal t : type 0, unresolved at
-- CHECK-NEXT: signal v : type 2, unresolved at
-- CHECK-NEXT: instance u in block 0: unit 0 at
-- CHECK-NEXT: port 0 => s
-- CHECK-NEXT: port 1 => t
-- CHECK-NEXT: process in block 0: process at
-- CHECK-NEXT: unknown 0
-- CHECK-NEXT: unknown 1
-- CHECK-NEXT: unknown 2
-- CHECK-NEXT: unknown 3
-- CHECK-NEXT: unknown 4
-- CHECK-NEXT: unknown 5 <= force in '1'
-- CHECK-NEXT: unknown 6 <= release out
-- CHECK-NEXT: v(0) <= force in '1'
-- CHECK-NEXT: p <= force out '1'
-- CHECK-NEXT: r <= release in
-- CHECK-NEXT: wait
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: what the statement does is not lowered where the target has no declaration that gives the force mode (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name, which is not lowered (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the target is an external name, which is not lowered (in work.top(rtl))
-- FILE: t.vhd
entity sub is
  port (o : out bit; io : inout bit);
end entity;
architecture a of sub is
begin
end architecture;
entity top is
  port (p : out bit; r : in bit);
end entity;
architecture rtl of top is
  signal s, t : bit;
  signal v : bit_vector(0 to 1);
  alias outer is << signal .top.u.o : bit >>;
begin
  u : entity work.sub port map (s, t);
  process
    alias eo is << signal .top.u.o : bit >>;
    alias eio is << signal .top.u.io : bit >>;
    alias again is eo;
    alias part is << signal .top.v : bit_vector(0 to 1) >>(1);
    alias own is v(0);
    alias port_out is p;
    alias port_in is r;
  begin
    eo <= force '1';
    eio <= release;
    again <= force '0';
    outer <= release;
    part <= force '1';
    eo <= force in '1';
    eio <= release out;
    own <= force '1';
    port_out <= force '1';
    port_in <= release;
    wait;
  end process;
end architecture;
