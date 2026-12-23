-- 'SUBTYPE of an object denotes the subtype the object has, with the
-- constraints its initial value gives a constant (LRM 5.3.2.2, 16.2.2):
-- locally static for a signal of a locally static subtype and a STRING
-- constant of a literal, globally static for a signal whose subtype
-- depends on a generic, which is no locally static case choice (LRM 9.4.2
-- f, 10.9).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.su entity t.vhd
-- CHECK-NEXT:   generic w : global subtype local
-- CHECK-NEXT:   40..41 4 : local
-- CHECK-NEXT: work.su(a) architecture t.vhd
-- CHECK-NEXT:   subtype lw : subtype local
-- CHECK-NEXT:   100..110 3 downto 0 : local
-- CHECK-NEXT:   100..101 3 : local
-- CHECK-NEXT:   109..110 0 : local
-- CHECK-NEXT:   156..170 w - 1 downto 0 : global
-- CHECK-NEXT:   156..161 w - 1 : global
-- CHECK-NEXT:   156..157 w : global
-- CHECK-NEXT:   160..161 1 : local
-- CHECK-NEXT:   169..170 0 : local
-- CHECK-NEXT:   constant cs : local subtype local
-- CHECK-NEXT:   199..204 "abc" : local
-- CHECK-NEXT:   subtype ls : subtype local
-- CHECK-NEXT:   278..279 0 : local
-- CHECK-NEXT:   298..299 n : none
-- CHECK-NEXT:   314..331 sl'subtype'length : local
-- CHECK-NEXT:   352..365 ls'length + 1 : local
-- CHECK-NEXT:   352..361 ls'length : local
-- CHECK-NEXT:   364..365 1 : local
-- CHECK-NEXT:   386..407 cs'subtype'length + 2 : local
-- CHECK-NEXT:   386..403 cs'subtype'length : local
-- CHECK-NEXT:   406..407 2 : local
-- CHECK-NEXT:   428..449 sg'subtype'length + 3 : global
-- CHECK-NEXT:   428..445 sg'subtype'length : global
-- CHECK-NEXT:   448..449 3 : local
-- CHECK-NEXT: t.vhd:428..449: error[DT0386]: this choice is only globally static, as the subtype sg'subtype denotes is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity su is
  generic (w : positive := 4);
end;
architecture a of su is
  subtype lw is bit_vector(3 downto 0);
  signal sl : lw;
  signal sg : bit_vector(w - 1 downto 0);
  constant cs : string := "abc";
  subtype ls is sl'subtype;
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when sl'subtype'length => null;
      when ls'length + 1 => null;
      when cs'subtype'length + 2 => null;
      when sg'subtype'length + 3 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
