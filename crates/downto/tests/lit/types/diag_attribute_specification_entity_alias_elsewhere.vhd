-- An attribute specification through an alias decorates the entity the
-- alias denotes, whatever its class, so it stands in the declarative part
-- that declares the entity (LRM 6.6.1, 7.2): an alias of a type, subtype,
-- component, subprogram or literal of a package, or of a design unit, does
-- not let an architecture decorate it. An overloaded designator decorates those of its
-- subprograms declared in the same part (7.2), and only those: the alias h
-- of another part beside a local h adds none.
-- diag_attribute_specification_alias_elsewhere.vhd has the objects.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:392..395: error[DT0331]: attribute att of type t, which alias at denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:427..430: error[DT0331]: attribute att of subtype st, which alias ast denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:466..469: error[DT0331]: attribute att of component c, which alias ac denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:506..509: error[DT0331]: attribute att of procedure p, which alias ap denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:546..549: error[DT0331]: attribute att of literal a, which alias al denotes, must be specified in the declarative part that declares it
-- CHECK-NEXT: t.vhd:606..609: error[DT0331]: attribute att of entity e, which alias ae denotes, must be specified in the declarative part that declares it
-- CHECK-NOT: error
-- FILE: t.vhd
package pk is
  type t is (a, b);
  subtype st is t range a to a;
  component c is
  end component;
  procedure p;
  function f return integer;
end package;
entity e is
end entity;
architecture x of e is
  attribute att : integer;
  alias at is work.pk.t;
  alias ast is work.pk.st;
  alias ac is work.pk.c;
  alias ap is work.pk.p [];
  alias al is work.pk.a [return work.pk.t];
  attribute att of at : type is 1;
  attribute att of ast : subtype is 1;
  attribute att of ac : component is 1;
  attribute att of ap : procedure is 1;
  attribute att of al : literal is 1;
  alias ae is work.e;
  attribute att of ae : entity is 1;
  alias h is work.pk.f [return integer];
  function h return bit;
  attribute att of h : function is 2;
  function h return bit is
  begin
    return '0';
  end function;
begin
end architecture;
