-- Each part of a composite that is resolved by its elements has its own number
-- of sources, wherever it stands, and a port is a source by way of the
-- conversions of its connection (WS-10, LRM 6.3, 6.4.2.3, 14.7.3.2). A null
-- slice gives no driver, whether its process has items or is refused.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: sources of r: item 1, item 2, item 3; fields (elements by work.p.wired[work.p.wires return std.standard.bit], by work.p.ends[work.p.wires return std.standard.bit])
-- CHECK-NEXT: 0: '0', '0' to 0, '1' to 1
-- CHECK-NEXT: 1: '1', '0' '1' to 1
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: '0'
-- CHECK-NEXT: 2: '1'
-- CHECK-NEXT: sources of g: item 4, item 5, item 6, item 7; elements elements by work.p.ends[work.p.wires return std.standard.bit]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: '0', '0' to 3, '1' to 4
-- CHECK-NEXT: 2: '1', '0' to 4, '1' to 5
-- CHECK-NEXT: 3: '0'
-- CHECK-NEXT: 4: '0'
-- CHECK-NEXT: 5: '1'
-- CHECK-NEXT: sources of c: block 1 connection 0; by work.p.wired[work.p.wires return std.standard.bit]
-- CHECK-NEXT: 0: '0', '0' to 0, '1' to 1
-- CHECK-NEXT: 1: '1'
-- CHECK-NEXT: sources of o: item 8; unresolved
-- FILE: t.vhd
package p is
  type wires is array (natural range <>) of bit;
  -- Its table has results for the numbers of sources there are alone.
  function ends(s : wires) return bit;
  function wired(s : wires) return bit;
  function same(x : bit) return bit;
  type rec is record v : wires(0 to 1); a : bit; end record;
  type grid is array (0 to 1) of wires(0 to 1);
end package;
package body p is
  function ends(s : wires) return bit is begin
    for i in s'low to s'high loop
      if s(i) = '0' then return '0'; end if;
    end loop;
    return '1';
  end function;
  function wired(s : wires) return bit is begin
    for i in s'range loop
      if s(i) = '1' then return '1'; end if;
    end loop;
    return '0';
  end function;
  function same(x : bit) return bit is begin return x; end function;
end package body;
use work.p.all;
entity top is port (a, b : in bit); end entity;
architecture rtl of top is
  signal r : (v (wired), a ends) rec;
  signal g : ((ends)) grid;
  signal c : wired bit;
  signal n : wires(3 downto 0);
begin
  process begin
    n(1 downto 2) <= "";
    wait for 1 ns;
  end process;
  n(1 downto 2) <= n(2 downto 3);
  r.v(1) <= a;
  r.v(1) <= b;
  r.a <= a;
  g(0) <= (a, b);
  g(1)(0) <= a;
  g(1)(1) <= a;
  g(1)(1) <= b;
  h : block is
    port (o : inout bit);
    port map (same(o) => same(c));
  begin
    o <= a;
  end block;
end architecture;
