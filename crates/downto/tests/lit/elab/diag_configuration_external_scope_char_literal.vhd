-- In the block configuration of the external block mid the text gives the
-- type mark tt no denotation, so the deviation DT0908 takes the type of
-- top(rtl). The character literal 'q' is another name: the text gives it
-- the literal of CHARACTER, so that is its only candidate in both modes
-- (LRM 3.4.2, 12.2, 12.3), and it is not a literal of tt (DT0318).
-- RUN: not downto elab --top work.cch lib2=lib2.vhd dc.vhd cch.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl) [configuration cch]
-- CHECK-NEXT:   m2: work.mid(rtl) [component mid]
-- CHECK-NEXT:     x: lib2.c(x) [component c]
-- CHECK-NEXT:       generic w : ?
-- CHECK-NEXT: cch.vhd:189..192: error[DT0318]: 'q' is not a literal of type tt
-- CHECK-NOT: {{[a-z]}}
-- FILE: lib2.vhd
entity c is
  generic (w : integer := 0);
end entity;

architecture x of c is
begin
end architecture;
-- FILE: dc.vhd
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
  type tt is ('p', 'q');
  component mid is
  end component;
begin
  m2 : mid;
end architecture;
-- FILE: cch.vhd
library lib2;
configuration cch of top is
  for rtl
    for m2 : mid
      use entity work.mid(rtl);
      for rtl
        for x : c
          use entity lib2.c(x) generic map (w => tt'pos('q'));
        end for;
      end for;
    end for;
  end for;
end configuration;
