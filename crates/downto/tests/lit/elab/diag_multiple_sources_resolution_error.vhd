-- A resolution indication with an error leaves the resolution of the
-- subtype unknown, so no second report follows the first: an undeclared
-- function, a function that is not a resolution function (DT0310), an
-- element resolution and a record element resolution that fail. A signal
-- or a port whose subtype failed is not checked either. Where a record
-- resolution fails for one element only, the other is still checked: z.a
-- has two sources and no resolution (LRM 6.4.2.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal t : bit
-- CHECK-NEXT:   signal u : bit
-- CHECK-NEXT:   signal v : bit_vector(1 downto 0)
-- CHECK-NEXT:   signal x : rec
-- CHECK-NEXT:   signal y : ?
-- CHECK-NEXT:   signal z : rec
-- CHECK-NEXT:   signal k : bit
-- CHECK-NEXT:   l1: work.leaf(a)
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   l2: work.leaf(a)
-- CHECK-NEXT:     port q : out ?
-- CHECK-NEXT:   _p0: assignment
-- CHECK-NEXT:     drives t
-- CHECK-NEXT:   _p1: assignment
-- CHECK-NEXT:     drives t
-- CHECK-NEXT:   _p2: assignment
-- CHECK-NEXT:     drives u
-- CHECK-NEXT:   _p3: assignment
-- CHECK-NEXT:     drives u
-- CHECK-NEXT:   _p4: assignment
-- CHECK-NEXT:     drives v
-- CHECK-NEXT:   _p5: assignment
-- CHECK-NEXT:     drives v
-- CHECK-NEXT:   _p6: assignment
-- CHECK-NEXT:     drives x
-- CHECK-NEXT:   _p7: assignment
-- CHECK-NEXT:     drives x
-- CHECK-NEXT:   _p8: assignment
-- CHECK-NEXT:   _p9: assignment
-- CHECK-NEXT:   _p10: assignment
-- CHECK-NEXT:     drives z
-- CHECK-NEXT:   _p11: assignment
-- CHECK-NEXT:     drives z
-- CHECK-NEXT: t.vhd:31..41: error[DT0206]: nosuchtype is not declared
-- CHECK-NEXT: t.vhd:315..323: error[DT0206]: nosuchfn is not declared
-- CHECK-NEXT: t.vhd:342..344: error[DT0310]: r2 is not a resolution function for bit: it must be a function of one parameter of a one-dimensional unconstrained array of bit, returning bit
-- CHECK-NEXT: t.vhd:364..372: error[DT0206]: nosuchfn is not declared
-- CHECK-NEXT: t.vhd:414..422: error[DT0206]: nosuchfn is not declared
-- CHECK-NEXT: t.vhd:426..434: error[DT0206]: nosuchfn is not declared
-- CHECK-NEXT: t.vhd:454..464: error[DT0206]: nosuchtype is not declared
-- CHECK-NEXT: t.vhd:479..495: error[DT0458]: signal z.a is not resolved and has 2 sources: process _p10 and process _p11 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:659..675: note: a source
-- CHECK-NEXT: t.vhd:678..694: note: a source
-- CHECK-NEXT: t.vhd:482..490: error[DT0206]: nosuchfn is not declared
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (q : out nosuchtype);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  function r2 (x : integer) return bit is
  begin
    return '0';
  end function;
  type rec is record
    a : bit;
    b : bit;
  end record;
  signal t : nosuchfn bit;
  signal u : r2 bit;
  signal v : (nosuchfn) bit_vector(1 downto 0);
  signal x : (a nosuchfn, b nosuchfn) rec;
  signal y : nosuchtype;
  signal z : (b nosuchfn) rec;
  signal k : bit;
begin
  t <= '1';
  t <= '0';
  u <= '1';
  u <= '0';
  v <= "10";
  v <= "01";
  x <= ('0', '0');
  x <= ('1', '1');
  y <= '1';
  y <= '0';
  z <= ('0', '0');
  z <= ('1', '1');
  l1 : entity work.leaf port map (q => k);
  l2 : entity work.leaf port map (q => k);
end architecture;
