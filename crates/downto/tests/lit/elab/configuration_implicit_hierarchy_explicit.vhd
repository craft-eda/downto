-- The same hierarchy with explicit block configurations at every level for
-- m and b, and no item for n: the explicit items and the implicit ones bind
-- alike (LRM 3.4.2, 3.4.3, 7.3.3).
-- RUN: downto elab --top work.cfg3 lib2=lib2.vhd lib3=lib3.vhd t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cfg3]
-- CHECK-NEXT:   signal s : bit
-- CHECK-NEXT:   m: work.mid(rtl) [component mid]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:     l: work.low(rtl) [component low]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:       x: lib2.c(x) [component c]
-- CHECK-NEXT:         port d : in bit
-- CHECK-NEXT:   n: work.mid(rtl) [component mid]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:     l: work.low(rtl) [component low]
-- CHECK-NEXT:       port d : in bit
-- CHECK-NEXT:       x: lib2.c(x) [component c]
-- CHECK-NEXT:         port d : in bit
-- CHECK-NEXT:   b: work.both(rtl) [component both]
-- CHECK-NEXT:     port d : in bit
-- CHECK-NEXT:     x: unbound [component c]
-- CHECK-NOT: {{[a-z]}}
-- FILE: lib2.vhd
entity c is
  port (d : in bit);
end entity;
architecture x of c is
begin
end architecture;
-- FILE: lib3.vhd
entity c is
  port (d : in bit);
end entity;
architecture y of c is
begin
end architecture;
-- FILE: t.vhd
entity low is
  port (d : in bit);
end entity;
architecture rtl of low is
  component c is
    port (d : in bit);
  end component;
begin
  x : c port map (d => d);
end architecture;
entity mid is
  port (d : in bit);
end entity;
architecture rtl of mid is
  component c is
    port (d : in bit);
  end component;
  component low is
    port (d : in bit);
  end component;
begin
  x : c port map (d => d);
  l : low port map (d => d);
end architecture;
library lib3;
use lib3.all;
entity both is
  port (d : in bit);
end entity;
architecture rtl of both is
  component c is
    port (d : in bit);
  end component;
begin
  x : c port map (d => d);
end architecture;
entity top is
end entity;
architecture rtl of top is
  component mid is
    port (d : in bit);
  end component;
  component both is
    port (d : in bit);
  end component;
  signal s : bit;
begin
  m : mid port map (d => s);
  n : mid port map (d => s);
  b : both port map (d => s);
end architecture;
library lib2;
configuration cfg of top is
  use lib2.all;
  for rtl
    for m : mid
      use entity work.mid(rtl);
    end for;
    for n : mid
      use entity work.mid(rtl);
      for rtl
      end for;
    end for;
  end for;
end configuration;
library lib2;
configuration cfg2 of top is
  use lib2.all;
  for rtl
  end for;
end configuration;
library lib2;
configuration cfg3 of top is
  use lib2.all;
  for rtl
    for m : mid
      use entity work.mid(rtl);
      for rtl
        for l : low
          use entity work.low(rtl);
          for rtl
          end for;
        end for;
      end for;
    end for;
    for b : both
      use entity work.both(rtl);
      for rtl
      end for;
    end for;
  end for;
end configuration;
