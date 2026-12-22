-- A generic or port of an entity instance, component instance or block
-- declared of a generic type, or of a type of a generic package, has in the
-- instance the subtype the actuals give it, constraint included, as for a
-- package instantiation (LRM 6.5.3, 6.5.5, 6.5.7.2). An aggregate with
-- others associated in whole takes no index range from one that is not
-- fully constrained (DT0319; LRM 9.3.3.3 a), and a port of mode out left
-- open needs one that is (LRM 6.5.6.3). A formal whose generic type has no
-- actual is not judged again.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: t.vhd:690..705: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:726..741: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:795..810: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:831..846: error[DT0319]: the index range of an aggregate with others is not determined here: bit_vector has no index constraint
-- CHECK-NEXT: t.vhd:935..950: error[DT0319]: the index range of an aggregate with others is not determined here: string has no index constraint
-- CHECK-NEXT: t.vhd:1028..1043: error[DT0319]: the index range of an aggregate with others is not determined here: vec has no index constraint
-- CHECK-NEXT: t.vhd:1420..1421: error[DT0351]: generic t has no actual and no default (LRM 6.5.6.2)
-- CHECK-NEXT: t.vhd:1803..1804: error[DT0367]: port q of mode out is open, and its subtype is not fully constrained (LRM 6.5.6.3)
-- CHECK-NOT: error
-- FILE: t.vhd
package q is
  generic (type e);
  type vec is array (natural range <>) of e;
end;
package qi is new work.q generic map (e => bit);
entity sub is
  generic (type t; constant c : t);
  port (p : in t);
end;
architecture a of sub is
begin
end;
entity pk is
  generic (package g is new work.q generic map (<>); constant c : g.vec);
end;
architecture a of pk is
begin
end;
entity top is
end;
architecture a of top is
  subtype word is bit_vector(3 downto 0);
  signal s : word;
  component comp is
    generic (type t; constant c : t);
    port (p : in t);
  end component;
begin
  -- Unconstrained actual subtypes: no index range.
  u1 : entity work.sub
    generic map (t => bit_vector, c => (others => '0'))
    port map (p => (others => '0'));
  u2 : comp
    generic map (t => bit_vector, c => (others => '0'))
    port map (p => (others => '0'));
  b1 : block
    generic (type t; constant c : t);
    generic map (t => string, c => (others => 'a'));
  begin
  end block;
  u3 : entity work.pk generic map (g => work.qi, c => (others => '1'));
  -- Fully constrained actual subtypes give it.
  u4 : entity work.sub
    generic map (t => word, c => (others => '0'))
    port map (p => (others => '0'));
  u5 : comp
    generic map (t => bit_vector(0 to 3), c => (others => '0'))
    port map (p => (others => '0'));
  -- No actual for the generic type: nothing more is reported.
  u6 : entity work.sub
    generic map (c => (others => '0'))
    port map (p => s);
end;
entity so is
  generic (type t);
  port (q : out t);
end;
architecture a of so is
begin
end;
entity opn is
end;
architecture a of opn is
  subtype word is bit_vector(3 downto 0);
begin
  -- An output port left open needs a fully constrained subtype in the
  -- instance.
  o1 : entity work.so generic map (t => bit_vector) port map (q => open);
  o2 : entity work.so generic map (t => word) port map (q => open);
end;
