-- A component instance whose local generic has no value, after an error
-- reported for it, elaborates nothing beneath it, as an instance whose
-- generic fails: the design entity it is bound to is not elaborated.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   u1: not elaborated, a local generic has no value
-- CHECK-NEXT:   u2: work.leaf(a) [component leaf]
-- CHECK-NEXT:     port o : out bit
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT: t.vhd:207..215: warning[DT0446]: local generic q of component leaf is left unconnected: entity work.leaf has no formal generics, so the binding has no default generic map aspect (LRM 7.3.3) (in instance :top:u1)
-- CHECK-NEXT: t.vhd:207..215: warning[DT0446]: local generic q of component leaf is left unconnected: entity work.leaf has no formal generics, so the binding has no default generic map aspect (LRM 7.3.3) (in instance :top:u2)
-- CHECK-NEXT: t.vhd:219..220: error[DT0400]: value 0 is outside the range 1 to 2147483647 of positive (in instance :top:u1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (o : out bit);
end entity;
architecture a of leaf is
  signal s : bit;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component leaf is
    generic (q : positive := 0);
    port (o : out bit);
  end component;
  signal s : bit;
begin
  u1 : leaf port map (o => s);
  u2 : leaf generic map (q => 1) port map (o => s);
end architecture;
