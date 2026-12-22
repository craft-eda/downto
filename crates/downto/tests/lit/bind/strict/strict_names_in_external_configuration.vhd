-- Under --strict, names the text makes visible report nothing: in the
-- block configuration of the external block mid, lib3 from the context of
-- the configuration declaration and the declarations of mid (LRM 3.4.2,
-- 12.2); in the block configuration of the internal block b, lib2 from the
-- context of top(rtl), whose visibility extends into it (3.4.2, 12.3).
-- RUN: downto bind --strict lib2=lib2.vhd lib3=lib3.vhd ok.vhd 2>&1 | FileCheck %s
-- CHECK: lib2.c entity lib2.vhd
-- CHECK-NEXT: lib2.c(x) architecture lib2.vhd
-- CHECK-NEXT:   42..43 c -> lib2.c@entity
-- CHECK-NEXT: lib3.c entity lib3.vhd
-- CHECK-NEXT: lib3.c(y) architecture lib3.vhd
-- CHECK-NEXT:   43..44 c -> lib3.c@entity
-- CHECK-NEXT: work.cfg configuration ok.vhd
-- CHECK-NEXT:   389..392 top -> work.top@entity
-- CHECK-NEXT:   402..405 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT:   414..415 m -> work.top(rtl).m@label
-- CHECK-NEXT:   418..421 mid -> work.top(rtl).mid@component
-- CHECK-NEXT:   439..443 work -> work@library
-- CHECK-NEXT:   444..447 mid -> work.mid@entity
-- CHECK-NEXT:   448..451 rtl -> work.mid(rtl)@architecture
-- CHECK-NEXT:   464..467 rtl -> work.mid(rtl)@architecture
-- CHECK-NEXT:   480..481 x -> work.mid(rtl).x@label
-- CHECK-NEXT:   484..485 c -> work.mid(rtl).c@component
-- CHECK-NEXT:   507..511 lib3 -> lib3@library
-- CHECK-NEXT:   512..513 c -> lib3.c@entity
-- CHECK-NEXT:   514..515 y -> lib3.c(y)@architecture
-- CHECK-NEXT:   571..572 b -> work.top(rtl).b@label
-- CHECK-NEXT:   583..584 y -> work.top(rtl).b.y@label
-- CHECK-NEXT:   587..588 c -> work.top(rtl).c@component
-- CHECK-NEXT:   608..612 lib2 -> lib2@library
-- CHECK-NEXT:   613..614 c -> lib2.c@entity
-- CHECK-NEXT:   615..616 x -> lib2.c(x)@architecture
-- CHECK-NEXT: work.mid entity ok.vhd
-- CHECK-NEXT: work.mid(rtl) architecture ok.vhd
-- CHECK-NEXT:   47..50 mid -> work.mid@entity
-- CHECK-NEXT:   100..101 c -> work.mid(rtl).c@component
-- CHECK-NEXT: work.top entity ok.vhd
-- CHECK-NEXT: work.top(rtl) architecture ok.vhd
-- CHECK-NEXT:   167..171 lib2 -> lib2@library
-- CHECK-NEXT:   197..200 top -> work.top@entity
-- CHECK-NEXT:   286..289 mid -> work.top(rtl).mid@component
-- CHECK-NEXT:   319..320 c -> work.top(rtl).c@component
-- CHECK-NOT: {{[a-z]}}
-- FILE: lib2.vhd
entity c is
end entity;
architecture x of c is
begin
end architecture;
-- FILE: lib3.vhd
entity c is
end entity;

architecture y of c is
begin
end architecture;
-- FILE: ok.vhd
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
  component c is
  end component;
begin
  m : mid;
  b : block
  begin
    y : c;
  end block;
end architecture;

library lib3;
configuration cfg of top is
  for rtl
    for m : mid
      use entity work.mid(rtl);
      for rtl
        for x : c
          use entity lib3.c(y);
        end for;
      end for;
    end for;
    for b
      for y : c
        use entity lib2.c(x);
      end for;
    end for;
  end for;
end configuration;
