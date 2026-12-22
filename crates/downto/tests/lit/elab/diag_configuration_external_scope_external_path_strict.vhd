-- Under --strict, the library name lib2 in the block configuration of the
-- external block mid, which only the context of top(rtl) makes visible,
-- is DT0908 at the entity aspect and at the package pathname of the
-- external name (LRM 3.4.2, 12.2, 12.3).
-- RUN: not downto elab --strict --top work.cex lib2=lib2p.vhd dx.vhd cex.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cex]
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       generic w : ?
-- CHECK-NEXT: cex.vhd:140..144: error[DT0908]: the declarations visible here give lib2 no denotation, so it denotes one that a block an enclosing block configuration configures makes visible, although that visibility does not extend into the block configuration of an external block (LRM 3.4.2, 12.2, 12.3)
-- CHECK-NEXT: cex.vhd:180..184: error[DT0908]: the declarations visible here give lib2 no denotation, so it denotes one that a block an enclosing block configuration configures makes visible, although that visibility does not extend into the block configuration of an external block (LRM 3.4.2, 12.2, 12.3)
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
