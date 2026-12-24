-- A record type definition whose element is of a constrained composite
-- subtype defines an anonymous record type whose element is of the base
-- type, and the name of the record type denotes a subtype of it (LRM
-- 5.3.3). So ar'base'element, the base type of rr (LRM 5.3.2.1, 16.2.3),
-- has an unconstrained element f, is not fully constrained and is not
-- static, and neither is the array type ax of it (LRM 5.1, 9.4.2, 9.4.3):
-- ax'length as a case choice is not locally static (LRM 10.9). The base
-- type of a record type of scalar elements is fully constrained and
-- locally static (xs, axs), and so is ar'element, which is rr itself (y,
-- ay). A record whose element is of such a record type (rn) has a base
-- type whose element is the base type of rr (xn, axn).
-- RUN: not downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.b4 entity t.vhd
-- CHECK-NEXT: work.b4(a) architecture t.vhd
-- CHECK-NEXT:   type rr : subtype local
-- CHECK-NEXT:   77..87 3 downto 0 : local
-- CHECK-NEXT:   77..78 3 : local
-- CHECK-NEXT:   86..87 0 : local
-- CHECK-NEXT:   type rs : subtype local
-- CHECK-NEXT:   type rn : subtype local
-- CHECK-NEXT:   type ar : subtype none
-- CHECK-NEXT:   type as : subtype none
-- CHECK-NEXT:   type an : subtype none
-- CHECK-NEXT:   subtype x : subtype none
-- CHECK-NEXT:   subtype y : subtype local
-- CHECK-NEXT:   subtype xs : subtype local
-- CHECK-NEXT:   subtype xn : subtype none
-- CHECK-NEXT:   type ax : subtype none
-- CHECK-NEXT:   476..482 0 to 1 : local
-- CHECK-NEXT:   476..477 0 : local
-- CHECK-NEXT:   481..482 1 : local
-- CHECK-NEXT:   type ay : subtype local
-- CHECK-NEXT:   510..516 0 to 1 : local
-- CHECK-NEXT:   510..511 0 : local
-- CHECK-NEXT:   515..516 1 : local
-- CHECK-NEXT:   type axs : subtype local
-- CHECK-NEXT:   545..551 0 to 1 : local
-- CHECK-NEXT:   545..546 0 : local
-- CHECK-NEXT:   550..551 1 : local
-- CHECK-NEXT:   type axn : subtype none
-- CHECK-NEXT:   581..587 0 to 1 : local
-- CHECK-NEXT:   581..582 0 : local
-- CHECK-NEXT:   586..587 1 : local
-- CHECK-NEXT:   640..641 0 : local
-- CHECK-NEXT:   660..661 n : none
-- CHECK-NEXT:   676..685 ay'length : local
-- CHECK-NEXT:   706..721 axs'length + 10 : local
-- CHECK-NEXT:   706..716 axs'length : local
-- CHECK-NEXT:   719..721 10 : local
-- CHECK-NEXT:   742..756 ax'length + 20 : global
-- CHECK-NEXT:   742..751 ax'length : global
-- CHECK-NEXT:   754..756 20 : local
-- CHECK-NEXT:   777..792 axn'length + 30 : global
-- CHECK-NEXT:   777..787 axn'length : global
-- CHECK-NEXT:   790..792 30 : local
-- CHECK-NEXT: t.vhd:742..756: error[DT0386]: this choice is only globally static, as the subtype of ax is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NEXT: t.vhd:777..792: error[DT0386]: this choice is only globally static, as the subtype of axn is not locally static: it must be locally static (LRM 9.4.2, 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity b4 is end;
architecture a of b4 is
  type rr is record f : bit_vector(3 downto 0); end record;
  type rs is record i : integer; b : bit; end record;
  type rn is record r : rr; end record;
  type ar is array (natural range <>) of rr;
  type as is array (natural range <>) of rs;
  type an is array (natural range <>) of rn;
  subtype x is ar'base'element;
  subtype y is ar'element;
  subtype xs is as'base'element;
  subtype xn is an'base'element;
  type ax is array (0 to 1) of x;
  type ay is array (0 to 1) of y;
  type axs is array (0 to 1) of xs;
  type axn is array (0 to 1) of xn;
begin
  process
    variable n : integer := 0;
  begin
    case n is
      when ay'length => null;
      when axs'length + 10 => null;
      when ax'length + 20 => null;
      when axn'length + 30 => null;
      when others => null;
    end case;
    wait;
  end process;
end;
