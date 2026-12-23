-- In the fact form, each external name is `external SCOPE CLASS PATHNAME
-- TARGET`, with the region it appears in and the path of its object, or
-- `?` when it is bound to none; a driver through an external name is a
-- driver of the object's signal, in the instance that declares it, by the
-- process that assigns it.
-- RUN: downto elab --format=facts --top work.top t.vhd | FileCheck %s
-- CHECK: bounds :top:l s (3 downto 0)
-- CHECK-NEXT: driver :top:l s :top:g(0):p (0)
-- CHECK-NEXT: driver :top:l s :top:g(1):p (1)
-- CHECK-NEXT: external :top:b constant ^.l.k :top:l:k
-- CHECK-NEXT: external :top:g(0) signal .top.l.s :top:l:s
-- CHECK-NEXT: external :top:g(1) signal .top.l.s :top:l:s
-- CHECK-NEXT: instance :top top(rtl)
-- CHECK-NEXT: instance :top:l leaf(rtl)
-- CHECK-NEXT: process :top:g(0):p
-- CHECK-NEXT: process :top:g(1):p
-- CHECK-NEXT: scope :top
-- CHECK-NEXT: scope :top:b
-- CHECK-NEXT: scope :top:g(0)
-- CHECK-NEXT: scope :top:g(1)
-- CHECK-NEXT: scope :top:l
-- CHECK-NEXT: signal :top:l s
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity leaf is
end entity;
architecture rtl of leaf is
  signal s : bit_vector(3 downto 0);
  constant K : natural := 7;
begin
end architecture;

entity top is
end entity;
architecture rtl of top is
begin
  l : entity work.leaf;
  g : for i in 0 to 1 generate
    p : process is
    begin
      << signal .top.l.s : bit_vector(3 downto 0) >>(i) <= '1';
      wait;
    end process;
  end generate;
  b : block
    constant k : natural := << constant ^.l.k : natural >>;
  begin
  end block;
end architecture;
