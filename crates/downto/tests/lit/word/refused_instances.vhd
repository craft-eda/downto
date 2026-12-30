-- An instance is refused where a function of the source resolves the anonymous
-- signal of an actual or the port of a component that the design does not show. The
-- assignment of an actual is refused as that of the source would be (WS-11, WS-12,
-- LRM 6.5.6.3, 11.7.2, 14.7.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 2: work.top(rtl)
-- CHECK: data: b
-- CHECK-NEXT: signal <u3.r> in block 0 for instance 3 connection 1 at t.vhd:{{[0-9.]+}}: refused (attribute) at t.vhd:{{[0-9.]+}}: the attribute delayed reads the time, the activity or a driver
-- CHECK-NEXT: sources of q: instance 3 connection 2; unresolved
-- CHECK-NEXT: sources of x: instance 0 connection 1; unresolved
-- CHECK-NEXT: sources of y: instance 1 connection 1; unresolved
-- CHECK-NEXT: sources of z: instance 2 connection 1; unresolved
-- CHECK-NEXT: sources of s: item 0; unresolved
-- CHECK-NEXT: instance 0: refused (unknown) at t.vhd:{{[0-9.]+}}: a function of the source resolves the anonymous signal that has the value of the actual, which this version of the stage does not lower (LRM 6.5.6.3)
-- CHECK-NEXT: instance 1: refused (unknown) at t.vhd:{{[0-9.]+}}: a function of the source resolves the port of the component between the port and its actual, which the design does not show (LRM 11.7.2, 14.7.3.2)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: instance u0 is refused: a function of the source resolves the anonymous signal that has the value of the actual, which this version of the stage does not lower (LRM 6.5.6.3) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: instance u1 is refused: a function of the source resolves the port of the component between the port and its actual, which the design does not show (LRM 11.7.2, 14.7.3.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0705]: the driver of <u3.r> has no item: the attribute delayed reads the time, the activity or a driver (in work.top(rtl))
-- FILE: t.vhd
package p is
  type wire is ('0', '1', 'Z');
  type wires is array (natural range <>) of wire;
  function wired(s : wires) return wire;
  subtype net is wired wire;
end package;
package body p is
  function wired(s : wires) return wire is
  begin
    for i in s'range loop
      if s(i) = '0' then
        return '0';
      end if;
    end loop;
    return '1';
  end function;
end package body;
use work.p.all;
entity leaf is
  port (i : in wire; o : out wire);
end entity;
architecture rtl of leaf is
begin
  o <= i;
end architecture;
use work.p.all;
entity pulled is
  port (i : in net; o : out net);
end entity;
architecture rtl of pulled is
begin
  o <= i;
end architecture;
use work.p.all;
entity top is
  port (a : in wire; b : in bit; q : out bit; x, y, z : out wire; n : in natural);
end entity;
architecture rtl of top is
  component leaf is
    port (i : in wire; o : out net);
  end component;
  component macro is
    port (i : in natural; r : in bit; o : out bit);
  end component;
  function either(x : wire) return wire is
  begin
    return x;
  end function;
  signal s : bit;
begin
  -- The anonymous signal is resolved by a function of the source.
  u0 : entity work.pulled port map (i => either(either(a)), o => x);
  -- The port of the component is, between the entity and the signal.
  u1 : leaf port map (i => a, o => y);
  -- The entity has it itself, which it shows.
  u2 : entity work.pulled port map (i => a, o => z);
  -- The assignment reads what the stage does not lower, and is refused as
  -- the source would be.
  u3 : macro port map (i => n, r => s'delayed(1 ns) and b, o => q);
  s <= b;
end architecture;
