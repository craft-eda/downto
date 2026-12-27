-- A concurrent procedure call or assertion statement is the process it is
-- equivalent to, postponed where it says so (DS-8, LRM 11.4, 11.5). The
-- signals of all actuals of a call are in its sensitivity set, if one is
-- for a parameter of mode in or inout, and none otherwise. An assertion is
-- sensitive to those of its condition alone. One without signals runs once. The passive statements of the
-- entity come before those of the architecture (LRM 3.2.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process in block 0: assertion on nothing at
-- CHECK-NEXT: assert true report "too narrow" (1 to 10) severity failure
-- CHECK-NEXT: process watch in block 0: process on list clk at
-- CHECK-NEXT: assert (v /= "0000" (0 to 3)) : type 4
-- CHECK-NEXT: process in block 0: call on nothing at
-- CHECK-NEXT: call subprogram 0()
-- CHECK-NEXT: process in block 0: call on nothing at
-- CHECK-NEXT: call subprogram 1(z)
-- CHECK-NEXT: process joined in block 0: call on clk, v(2), s, t at
-- CHECK-NEXT: call subprogram 2(clk, v(2), s, t)
-- CHECK-NEXT: process in block 0: postponed call on x, y, v(1), v(0), clk at
-- CHECK-NEXT: call subprogram 2(clk, (v(1) and v(0)), y, x)
-- CHECK-NEXT: process checked in block 0: assertion on s, t at
-- CHECK-NEXT: assert (s = t) : type 4 report type 1'image(v(3)) : type 10 severity warning
-- CHECK-NEXT: process in block 0: postponed assertion on v(0) at
-- CHECK-NEXT: assert (v(0) = '0') : type 4
-- CHECK-NEXT: subprogram 0: procedure work.top(rtl).none[] in block 0 at
-- CHECK-NEXT: subprogram 1: procedure work.top(rtl).drive[std.standard.bit] in block 0 at
-- CHECK-NEXT: parameter o : signal out type 1 at
-- CHECK-NEXT: o <= '1'
-- CHECK-NEXT: subprogram 2: procedure work.top(rtl).join[std.standard.bit, std.standard.bit, std.standard.bit, std.standard.bit] in block 0 at
-- CHECK-NEXT: parameter a : signal in type 1 at
-- CHECK-NEXT: parameter b : constant in type 1 at
-- CHECK-NEXT: parameter c : signal out type 1 at
-- CHECK-NEXT: parameter d : signal inout type 1 at
-- CHECK-NEXT: c <= (a and b) : type 9
-- FILE: t.vhd
entity top is
  generic (n : positive := 4);
  port (clk : in bit; v : in bit_vector(3 downto 0));
begin
  assert n > 2 report "too narrow" severity failure;
  watch : process (clk)
  begin
    assert v /= "0000";
  end process;
end entity;
architecture rtl of top is
  signal s, t, x, y, z : bit;
  procedure none is
  begin
  end procedure;
  procedure join(signal a : in bit; b : in bit; signal c : out bit; signal d : inout bit) is
  begin
    c <= a and b;
  end procedure;
  procedure drive(signal o : out bit) is
  begin
    o <= '1';
  end procedure;
begin
  none;
  drive(z);
  joined : join(clk, v(2), s, t);
  postponed join(d => x, c => y, b => v(1) and v(0), a => clk);
  checked : assert s = t report bit'image(v(3)) severity warning;
  postponed assert v(0) = '0';
end architecture;
