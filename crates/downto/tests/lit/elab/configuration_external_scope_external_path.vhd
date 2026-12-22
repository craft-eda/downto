-- The library lib2 is named only by the context of top(rtl). In the block
-- configuration of the external block mid, the text gives it no
-- denotation, at the entity aspect and at the package pathname of the
-- external name alike (LRM 3.4.2, 12.2, 12.3), so the deviation DT0908
-- takes it, accepted silently by default. The external name is bound at
-- elaboration, which leaves w without a value here.
-- RUN: downto elab --top work.cex lib2=lib2p.vhd dx.vhd cex.vhd | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cex]
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       generic w : ?
-- CHECK-NOT: {{[a-z]}}
-- FILE: lib2p.vhd
entity c is
  generic (w : integer := 0);
end entity;

architecture x of c is
begin
end architecture;

package pk is
  constant kt : integer := 8;
end package;
-- FILE: dx.vhd
entity mid is
end entity;

architecture rtl of mid is
  component c is
    generic (w : integer := 0);
  end component;
begin
  x : c;
end architecture;

entity top is
end entity;

library lib2;
architecture rtl of top is
  component mid is
  end component;
begin
  m2 : mid;
end architecture;
-- FILE: cex.vhd
configuration cex of top is
  for rtl
    for m2 : mid
      use entity work.mid(rtl);
      for rtl
        for x : c
          use entity lib2.c(x) generic map (w => <<constant @lib2.pk.kt : integer>>);
        end for;
      end for;
    end for;
  end for;
end configuration;
