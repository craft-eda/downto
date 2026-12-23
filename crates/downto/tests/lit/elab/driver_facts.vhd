-- In the fact form, `process PATH` names each process by the path of its
-- block and its label, and `driver SCOPE SIGNAL PROCESS [PART]` each
-- declared signal a process drives (LRM 14.7.2), with the part of it, if
-- not the whole: through an out port of an instance, a component instance
-- bound by a configuration and a block port, a driver of the port is one
-- of the signal its actual names (6.4.2.3, 14.3.5), at the elements the
-- port is associated with.
-- RUN: downto elab --format=facts --top work.cfg t.vhd | FileCheck %s
-- CHECK: bounds :top r -
-- CHECK-NEXT: bounds :top v (7 downto 0)
-- CHECK-NEXT: bounds :top:direct q (1 downto 0)
-- CHECK-NEXT: bounds :top:via q (1 downto 0)
-- CHECK-NEXT: driver :top r :top:watch
-- CHECK-NEXT: driver :top v :top:b:_p0 (3 downto 2)
-- CHECK-NEXT: driver :top v :top:direct:_p0 (7)
-- CHECK-NEXT: driver :top v :top:direct:low (6)
-- CHECK-NEXT: driver :top v :top:gen(0):_p0 (0)
-- CHECK-NEXT: driver :top v :top:gen(1):_p0 (1)
-- CHECK-NEXT: driver :top v :top:via:_p0 (5)
-- CHECK-NEXT: driver :top v :top:via:low (4)
-- CHECK-NEXT: instance :top top(rtl)
-- CHECK-NEXT: instance :top:direct leaf(a)
-- CHECK-NEXT: instance :top:via leaf(a)
-- CHECK-NEXT: port :top:direct q out
-- CHECK-NEXT: port :top:via q out
-- CHECK-NEXT: process :top:b:_p0
-- CHECK-NEXT: process :top:direct:_p0
-- CHECK-NEXT: process :top:direct:low
-- CHECK-NEXT: process :top:gen(0):_p0
-- CHECK-NEXT: process :top:gen(1):_p0
-- CHECK-NEXT: process :top:via:_p0
-- CHECK-NEXT: process :top:via:low
-- CHECK-NEXT: process :top:watch
-- CHECK-NEXT: scope :top
-- CHECK-NEXT: scope :top:b
-- CHECK-NEXT: scope :top:direct
-- CHECK-NEXT: scope :top:gen(0)
-- CHECK-NEXT: scope :top:gen(1)
-- CHECK-NEXT: scope :top:via
-- CHECK-NEXT: signal :top r
-- CHECK-NEXT: signal :top v
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
  port (q : out bit_vector(1 downto 0));
end entity;
architecture a of leaf is
begin
  q(1) <= '1';
  low : q(0) <= '0';
end architecture;
entity top is
end entity;
architecture rtl of top is
  component cell is
    port (q : out bit_vector(1 downto 0));
  end component;
  signal v : bit_vector(7 downto 0);
  signal r : bit;
begin
  direct : entity work.leaf port map (q => v(7 downto 6));
  via : component cell port map (q => v(5 downto 4));
  b : block is
    port (bo : out bit_vector(1 downto 0));
    port map (bo => v(3 downto 2));
  begin
    bo <= "00";
  end block;
  gen : for i in 0 to 1 generate
    v(i) <= '1';
  end generate;
  watch : process (v) is
  begin
    r <= v(0);
  end process;
end architecture;
configuration cfg of top is
  for rtl
    for via : cell
      use entity work.leaf(a);
    end for;
  end for;
end configuration;
