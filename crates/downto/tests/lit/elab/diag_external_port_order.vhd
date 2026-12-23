-- Every port of an instance or block is elaborated before any of its port
-- associations (LRM 14.3.1, 14.3.4), after all of its generics. A port
-- actual may denote any port of the same instance, the one declared after
-- its formal included, and any generic; a generic actual may not denote
-- the generic it is the actual of.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal t : bit
-- CHECK-NEXT:   external signal .top.v.e : bit -> :top:v:e
-- CHECK-NEXT:   external signal .top.w.d : bit -> :top:w:d
-- CHECK-NEXT:   external constant .top.w.g : integer -> :top:w:g
-- CHECK-NEXT:   external constant .top.x.g : integer -> :top:x:g
-- CHECK-NEXT:   external signal .top.b.q : bit -> :top:b:q
-- CHECK-NEXT:   v: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 1
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     port e : in bit
-- CHECK-NEXT:     port n : in integer
-- CHECK-NEXT:   w: work.cell(a)
-- CHECK-NEXT:     generic g : integer = 1
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     port e : in bit
-- CHECK-NEXT:     port n : in integer
-- CHECK-NEXT:   x: work.cell(a)
-- CHECK-NEXT:     generic g : ?
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     port e : in bit
-- CHECK-NEXT:     port n : in integer
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     port p : in bit
-- CHECK-NEXT:     port q : in bit
-- CHECK-NEXT: t.vhd:485..518: error[DT0465]: g at :top:x:g is not yet elaborated where the external name is read during elaboration: the name is in its own declaration (LRM 14.2) (in instance :top)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity cell is
  generic (g : integer := 1);
  port (d : in bit := '0'; e : in bit := '0'; n : in integer := 0);
end entity;
architecture a of cell is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal t : bit;
begin
  v : entity work.cell port map (d => << signal .top.v.e : bit >>, e => t);
  w : entity work.cell port map (d => t, e => << signal .top.w.d : bit >>, n => << constant .top.w.g : integer >>);
  x : entity work.cell generic map (g => << constant .top.x.g : integer >>);
  b : block
    port (p : in bit; q : in bit);
    port map (p => << signal .top.b.q : bit >>, q => t);
  begin
  end block;
end architecture;
