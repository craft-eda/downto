-- Each association element of a port map is a source of its own (LRM
-- 6.4.2.3): two ports of one instance, or two parts of one port, that are
-- associated with one scalar are two sources of it. The out port of a
-- component instance is a source whether the instance is bound or not.
-- The report counts every source of the scalars it names, names the
-- first four and notes where each of those is.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal both : bit
-- CHECK-NEXT:   signal halves : bit
-- CHECK-NEXT:   signal kept : bit
-- CHECK-NEXT:   signal many : bit
-- CHECK-NEXT:   signal v : bit_vector(3 downto 0)
-- CHECK-NEXT:   u1: work.pair(a)
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:     port r : out bit
-- CHECK-NEXT:   u2: work.wide(a)
-- CHECK-NEXT:     port q : out bit_vector(1 downto 0)
-- CHECK-NEXT:   u3: work.wide(a)
-- CHECK-NEXT:     port q : out bit_vector(1 downto 0)
-- CHECK-NEXT:   free: unbound [component missing]
-- CHECK-NEXT:   m1: work.pair(a)
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:     port r : out bit
-- CHECK-NEXT:   m2: work.pair(a)
-- CHECK-NEXT:     port q : out bit
-- CHECK-NEXT:     port r : out bit
-- CHECK-NEXT:   _p0: assignment
-- CHECK-NEXT:     drives kept
-- CHECK-NEXT:   _p1: assignment
-- CHECK-NEXT:     drives many
-- CHECK-NEXT:   _p2: assignment
-- CHECK-NEXT:     drives many
-- CHECK-NEXT: t.vhd:353..356: error[DT0458]: signal both is not resolved and has 2 sources: port q of instance u1 and port r of instance u1 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:505..509: note: a source
-- CHECK-NEXT: t.vhd:516..520: note: a source
-- CHECK-NEXT: t.vhd:376..379: error[DT0458]: signal halves is not resolved and has 2 sources: port q of instance u2, association 1 and port q of instance u2, association 2 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:565..571: note: a source
-- CHECK-NEXT: t.vhd:581..587: note: a source
-- CHECK-NEXT: t.vhd:397..400: error[DT0458]: signal kept is not resolved and has 2 sources: port q of instance free and process _p0 (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:695..699: note: a source
-- CHECK-NEXT: t.vhd:704..716: note: a source
-- CHECK-NEXT: t.vhd:418..421: error[DT0458]: signal many is not resolved and has 5 sources: process _p1, process _p2, port q of instance m1, port q of instance m2 and 1 more (LRM 6.4.2.3) (in instance :top)
-- CHECK-NEXT: t.vhd:719..731: note: a source
-- CHECK-NEXT: t.vhd:734..746: note: a source
-- CHECK-NEXT: t.vhd:786..790: note: a source
-- CHECK-NEXT: t.vhd:843..847: note: a source
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity pair is
  port (q, r : out bit);
end entity;
architecture a of pair is
begin
end architecture;
entity wide is
  port (q : out bit_vector(1 downto 0));
end entity;
architecture a of wide is
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  component missing is
    port (q : out bit);
  end component;
  signal both : bit;
  signal halves : bit;
  signal kept : bit;
  signal many : bit;
  signal v : bit_vector(3 downto 0);
begin
  u1 : entity work.pair port map (q => both, r => both);
  u2 : entity work.wide port map (q(0) => halves, q(1) => halves);
  u3 : entity work.wide port map (q(1) => v(3), q(0) => v(2));
  free : component missing port map (q => kept);
  kept <= '1';
  many <= '0';
  many <= '1';
  m1 : entity work.pair port map (q => many, r => open);
  m2 : entity work.pair port map (q => many, r => many);
end architecture;
