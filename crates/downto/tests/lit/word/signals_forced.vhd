-- A force of mode in is of the value that is read of a signal, and one of mode out
-- of the value that it gives as a source, so the table tells the two apart (LRM
-- 10.5.2.1, 14.7.3.2, 14.7.3.3). Without a mode it is that of the target.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: sources of i: process 5, effective value forced; unresolved
-- CHECK-NEXT: sources of o: item 0, process 5, effective value forced; unresolved
-- CHECK-NEXT: sources of p: item 1, process 5, driving value forced; unresolved
-- CHECK-NEXT: sources of q: process 5, driving value forced, effective value forced; unresolved
-- CHECK-NEXT: sources of r: item 2, process 5, driving value forced; unresolved
-- CHECK-NEXT: sources of s: item 3, process 5, effective value forced; unresolved
-- CHECK-NEXT: sources of t: item 4, process 5, driving value forced; unresolved
-- CHECK-NEXT: sources of u: process 5, driving value forced, effective value forced; unresolved
-- FILE: t.vhd
entity top is
  port (a : in bit; i : in bit; o, p, q : out bit; r : inout bit);
end entity;
architecture rtl of top is
  signal s, t, u : bit;
  procedure hold(signal x : in bit) is begin
    x <= force '1';
  end procedure;
  procedure drive(signal x : out bit) is begin
    x <= release;
  end procedure;
begin
  o <= a;
  p <= a;
  r <= a;
  s <= a;
  t <= a;
  process begin
    wait for 1 ns;
    o <= force in '1';
    p <= force '1';
    q <= force out '1';
    q <= release in;
    r <= force '0';
    i <= force '0';
    s <= force '1';
    t <= force out '1';
    hold(u);
    drive(u);
    wait;
  end process;
end architecture;
