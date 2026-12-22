-- Under --strict, a name in the block configuration of an external block,
-- or in its configuration items, that denotes a declaration visible there
-- only through the block an enclosing block configuration configures is
-- the deviation DT0908, as the text does not extend that scope or
-- visibility into such a block configuration (LRM 3.4.2, 12.2, 12.3).
-- Here lib2 comes from the context of top(rtl) alone. The name keeps its
-- denotation.
-- RUN: not downto bind --strict lib2=lib2.vhd t.vhd 2>&1 | FileCheck %s
-- CHECK: lib2.c entity lib2.vhd
-- CHECK-NEXT: lib2.c(x) architecture lib2.vhd
-- CHECK-NEXT:   42..43 c -> lib2.c@entity
-- CHECK-NEXT: work.cfg configuration t.vhd
-- CHECK-NEXT:   297..300 top -> work.top@entity
-- CHECK-NEXT:   310..313 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT:   322..323 m -> work.top(rtl).m@label
-- CHECK-NEXT:   326..329 mid -> work.top(rtl).mid@component
-- CHECK-NEXT:   347..351 work -> work@library
-- CHECK-NEXT:   352..355 mid -> work.mid@entity
-- CHECK-NEXT:   356..359 rtl -> work.mid(rtl)@architecture
-- CHECK-NEXT:   372..375 rtl -> work.mid(rtl)@architecture
-- CHECK-NEXT:   388..389 x -> work.mid(rtl).x@label
-- CHECK-NEXT:   392..393 c -> work.mid(rtl).c@component
-- CHECK-NEXT:   415..419 lib2 -> lib2@library
-- CHECK-NEXT:   420..421 c -> lib2.c@entity
-- CHECK-NEXT:   422..423 x -> lib2.c(x)@architecture
-- CHECK-NEXT: work.mid entity t.vhd
-- CHECK-NEXT: work.mid(rtl) architecture t.vhd
-- CHECK-NEXT:   47..50 mid -> work.mid@entity
-- CHECK-NEXT:   100..101 c -> work.mid(rtl).c@component
-- CHECK-NEXT: work.top entity t.vhd
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT:   167..171 lib2 -> lib2@library
-- CHECK-NEXT:   197..200 top -> work.top@entity
-- CHECK-NEXT:   252..255 mid -> work.top(rtl).mid@component
-- CHECK-NEXT: t.vhd:415..419: error[DT0908]: the declarations visible here give lib2 no denotation, so it denotes one that a block an enclosing block configuration configures makes visible, although that visibility does not extend into the block configuration of an external block (LRM 3.4.2, 12.2, 12.3)
-- CHECK-NOT: {{[a-z]}}
-- FILE: lib2.vhd
entity c is
end entity;
architecture x of c is
begin
end architecture;
-- FILE: t.vhd
entity mid is
end entity;

architecture rtl of mid is
  component c is
  end component;
begin
  x : c;
end architecture;

entity top is
end entity;

library lib2;
use lib2.all;
architecture rtl of top is
  component mid is
  end component;
begin
  m : mid;
end architecture;

configuration cfg of top is
  for rtl
    for m : mid
      use entity work.mid(rtl);
      for rtl
        for x : c
          use entity lib2.c(x);
        end for;
      end for;
    end for;
  end for;
end configuration;
