-- Under --strict the object aliases of static names are accepted: an
-- indexed name of an array of access values is a static name, as its
-- prefix is not of an access type, and so are the other forms of
-- alias_static_names.vhd (LRM 6.6.2 c, 8.1).
-- RUN: downto types --strict t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
entity t is generic (g : natural := 3); end;
architecture a of t is
  type rr is record f : integer; v : bit_vector(3 downto 0); end record;
  type al is access bit_vector(3 downto 0);
  type pa is array (0 to 1) of al;
  constant k : integer := 2;
  signal s : bit_vector(7 downto 0);
  signal r : rr;
  alias a1 is s;
  alias a2 is r.f;
  alias a3 is s(k);
  alias a4 is s(g downto 0);
  alias a5 is r.v(1 downto 0);
  alias a6 is <<signal .t.s : bit_vector(7 downto 0)>>;
begin
  process
    variable v : bit_vector(3 downto 0);
    variable q : pa;
    alias b1 is v(k);
    alias b2 : bit_vector is v(g downto 0);
    alias b3 is q(1);
  begin
    wait;
  end process;
end;
