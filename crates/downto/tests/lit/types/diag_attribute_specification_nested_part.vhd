-- Every specification stands immediately within the declarative part that
-- declares its named entity, or for an interface object immediately
-- within that of its owner (LRM 7.1, 7.2). A subprogram or package
-- declared in that part is another declarative part, so a specification
-- there of an outer object is illegal: DT0331 through an alias, DT0206
-- naming the object, which is not declared in that part. So is one of a
-- port from a subprogram of its entity, of a parameter from a subprogram
-- nested in its own, and a second value of an attribute given there; so
-- is one from a package in a subprogram of the subprogram's variable or
-- parameter. An object made visible by a use clause is declared in
-- another unit.
-- attribute_specification_through_local_alias.vhd is the twin.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:160..163: error[DT0331]: attribute lat of port pp, which alias e denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:343..346: error[DT0331]: attribute lat of signal s1, which alias e denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:441..444: error[DT0331]: attribute lat of signal s2, which alias e denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:518..520: error[DT0206]: s3 is not declared in this declarative part
-- CHECK-NEXT: t.vhd:636..638: error[DT0206]: s4 is not declared in this declarative part
-- CHECK-NEXT: t.vhd:775..778: error[DT0331]: attribute lat of parameter x, which alias e denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:884..887: error[DT0331]: attribute lat of signal sig, which alias es denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:928..931: error[DT0206]: sig is not declared in this declarative part
-- CHECK-NEXT: t.vhd:1054..1057: error[DT0331]: attribute lat of variable v, which alias e denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:1118..1121: error[DT0331]: attribute lat of parameter k, which alias ek denotes, must be specified in the declarative part that declares it
-- CHECK-NOT: error
-- FILE: t.vhd
package pk is
  signal sig : bit;
end package;
entity ns is
  port (pp : in bit);
  attribute lat : integer;
  procedure pe is
    alias e is pp;
    attribute lat of e : signal is 1;
  begin
  end procedure;
end entity;
use work.pk.sig;
architecture a of ns is
  signal s1, s2, s3, s4 : bit;
  procedure p is
    alias e is s1;
    attribute lat of e : signal is 2;
  begin
  end procedure;
  package lp is
    alias e is s2;
    attribute lat of e : signal is 3;
  end package;
  procedure q is
    attribute lat of s3 : signal is 4;
  begin
  end procedure;
  attribute lat of s4 : signal is 5;
  procedure r is
    attribute lat of s4 : signal is 6;
  begin
  end procedure;
  procedure px(signal x : in bit) is
    procedure inner is
      alias e is x;
      attribute lat of e : signal is 7;
    begin
    end procedure;
  begin
  end procedure;
  alias es is sig;
  attribute lat of es : signal is 8;
  attribute lat of sig : signal is 9;
  procedure pk(k : integer) is
    variable v : bit;
    package lp is
      alias e is v;
      attribute lat of e : variable is 10;
      alias ek is k;
      attribute lat of ek : constant is 11;
    end package;
  begin
  end procedure;
begin
end architecture;
