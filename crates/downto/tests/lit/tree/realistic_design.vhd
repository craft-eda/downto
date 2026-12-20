library ieee, work;
use ieee.std_logic_1164.all, ieee.numeric_std.all;
context work.ctx;

context ctx is
  library ieee;
  use ieee.std_logic_1164.all;
end context ctx;

package types is
  generic (type element_t; constant depth : positive := 4;
           function to_str (x : element_t) return string is <>;
           package fp is new work.float_generic generic map (<>));
  type state_t is (idle, busy, 'x', done);
  type word_t is range -2**31 to 2**31 - 1;
  type real_t is range 0.0 to 1.0e3;
  type time_t is range 0 to 1e15
    units
      fs;
      ps = 1000 fs;
      ns = 1000 ps;
    end units time_t;
  type mem_t is array (natural range <>, integer range <>) of std_logic_vector;
  type matrix is array (0 to 3, t'range) of bit;
  type rec_t is record
    a, b : integer;
    c : std_logic_vector(7 downto 0);
  end record rec_t;
  type ptr_t is access rec_t;
  type file_t is file of character;
  type node_t;
  type list_t is protected
    procedure push (x : integer);
    impure function pop return integer;
    function "+" (l, r : rec_t) return rec_t;
  end protected list_t;
  subtype byte is std_logic_vector(7 downto 0);
  subtype rbit is resolved std_ulogic;
  subtype rvec is (resolved) std_ulogic_vector;
  subtype rrec is (a resolved, b (resolved)) rec_t;
  subtype small is integer range 0 to 15;
  subtype arr_c is mem_t(0 to 3)(open)(7 downto 0);
  subtype rec_c is rec2_t(f(0 to 3), g(open)(1 downto 0));
  constant c1 : integer := 16#FF# + 8#17# * 2#1010#;
  constant c2 : time := 10 ns;
  constant c3 : string := "hello" & 'x' & "world";
  constant c4 : std_logic_vector := x"FF" & b"1010" & 12d"5";
  constant c5 : rec_t := (a => 1, b => 2, c => (others => '0'));
  constant c6 : mem_t := ((1, 2), (3, 4), others => (others => 0));
  constant c7 : integer;
  signal s1, s2 : std_logic := '0';
  signal s3 : rbit register;
  shared variable sv : list_t;
  file f1 : text open read_mode is "in.txt";
  file f2 : text is "out.txt";
  alias a1 is s1;
  alias a2 : std_logic_vector(3 downto 0) is c4(7 downto 4);
  alias "and" is ieee.std_logic_1164."and" [std_ulogic, std_ulogic return UX01];
  alias 'x' is std_logic.'X';
  attribute keep : boolean;
  attribute keep of s1, s2 : signal is true;
  attribute keep of all : constant is false;
  attribute foo of "and" [bit, bit return bit] : function is 3;
  component comp is
    generic (n : natural);
    port (a : in bit; b : out bit_vector(n-1 downto 0));
  end component comp;
  group pair is (signal, signal);
  group many is (label <>);
  group g1 : pair (s1, s2);
  disconnect s3 : rbit after 5 ns;
  disconnect all : rbit after 1 ns;
  function f (x : integer) return integer;
  function g generic (type t) parameter (x : t) return t;
  procedure p (signal s : out std_logic; variable v : inout integer; constant c : in integer := 0; file ff : text);
  function inst is new g generic map (t => integer);
  procedure pinst is new p;
  package nested is new work.gen generic map (n => 3);
end package types;

package body types is
  type list_t is protected body
    variable v : integer := 0;
    procedure push (x : integer) is begin v := x; end procedure push;
    impure function pop return integer is begin return v; end;
    function "+" (l, r : rec_t) return rec_t is begin return l; end "+";
  end protected body list_t;
  constant c7 : integer := 5;
  function f (x : integer) return integer is
    variable r : integer;
    function inner return integer is begin return 1; end function;
  begin
    for i in 0 to 3 loop
      if x > i then r := r + 1; elsif x = 0 then null; else exit; end if;
    end loop;
    case x is when 0 | 1 => r := 0; when others => null; end case;
    while r > 0 loop r := r - 1; end loop;
    return r;
  end function f;
  procedure p (signal s : out std_logic; variable v : inout integer; constant c : in integer := 0; file ff : text) is
  begin
    s <= '1';
  end procedure;
end package body types;

entity top is
  generic (W : positive := 8; type T; package P is new work.pk generic map (default));
  port (
    clk, rst : in  std_logic;
    d        : in  std_logic_vector(W - 1 downto 0) := (others => '0');
    q        : out std_logic_vector(W - 1 downto 0);
    io       : inout std_logic bus;
    b        : buffer bit;
    l        : linkage bit
  );
  constant k : integer := W * 2;
begin
  assert W > 0 report "bad" severity failure;
  passive: process is begin wait; end process;
end entity top;

architecture rtl of top is
  signal r : unsigned(W - 1 downto 0);
  signal x : boolean := ?? '1';
  constant e1 : integer := <<signal .top.u1.s : std_logic>>'length;
  alias ext is <<signal ^.^.blk.sig : std_logic_vector(3 downto 0)>>;
  alias pk is <<constant @lib.pkg.c : integer>>;
  alias gen is <<variable .top.g(3).u.v : integer>>;
  constant q1 : std_logic_vector := std_logic_vector'(x"00");
  constant q2 : integer := integer'(3);
  constant al : ptr_t := new rec_t'(1, 2, x"00");
  constant al2 : ptr_t := new rec_t;
  constant at1 : integer := r'length + r'high(1) + t'image(3)'length;
  constant cv : integer := to_integer(unsigned(d(3 downto 0))) + f(x => 1, y => open);
  constant mt : boolean := (a ?= b) and (c ?/= d) and (a ?< b);
  constant lo : bit := a and b and c;
  constant lx : bit := a xor b xor c;
  constant sh : bit_vector := v sll 2;
  constant ex : integer := -a mod b + abs c * 2;
  constant nt : bit := not a and b;
  constant un : bit := and v;
  constant sl : integer := x(0 to 3)'length + x(natural range 0 to 2)'length;
  constant ag : rec_t := (1 to 3 | 5 => '1', idx => '0');
  for u1 : comp use entity work.leaf(rtl) generic map (n => 4) port map (a => open, b => b);
  for all : comp use configuration work.cfg;
  for others : comp use open;
begin
  r <= r + 1 when rising_edge(clk) else r;
  u1 : entity work.leaf port map (clk => clk);
  u2 : component comp generic map (4) port map (a => '0', b => open);
  blk : block is
    signal t : bit;
    component inner is end component;
  begin
    t <= '1';
  end block blk;
  gen1 : for i in 0 to 3 generate
    signal z : bit;
  begin
    z <= '0';
  end generate gen1;
  gen2 : if a1: W > 8 generate
    signal z : bit;
  begin
  end a1;
  elsif a2: W > 4 generate
  else generate
    function ff return bit is begin return '0'; end;
  begin
  end;
  end generate gen2;
  gen3 : case W generate
    when 8 => assert true;
    when others => end;
  end generate;
  process (all)
    type tt is record a : bit; end record;
    type pt is range 0 to 9 units u; v = 10 u; end units;
    variable vv : integer;
  begin
    case? s1 is when '1' => null; when others => null; end case?;
    l1: loop exit l1 when vv = 0; end loop l1;
    if a then if b then null; end if; end if;
  end process;
  p2 : postponed process begin wait on clk; end postponed process p2;
end architecture rtl;

configuration cfg of top is
  use work.all;
  for rtl
    for u1 : comp use entity work.leaf(rtl); end for;
    for gen1(0)
      for all : comp use open; end for;
    end for;
  end for;
end configuration cfg;

package inst is new work.types generic map (element_t => integer, to_str => to_string);

vunit v1 (top) {
  default clock is rising_edge(clk);
  assert always (a -> next b);
}
-- RUN: downto tree %s 2>&1 | FileCheck %s
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK: ContextReference@
-- CHECK: ContextDeclaration@
-- CHECK: PackageDeclaration@
-- CHECK: PhysicalTypeDefinition@
-- CHECK: ProtectedTypeDefinition@
-- CHECK: SubprogramInstantiation@
-- CHECK: PackageInstantiation@
-- CHECK: PackageBody@
-- CHECK: ProtectedTypeBody@
-- CHECK: SubprogramBody@
-- CHECK: EntityDeclaration@
-- CHECK: InterfacePackageDeclaration@
-- CHECK: ConcurrentStatements@4331..4421
-- CHECK-NEXT: ConcurrentAssertion@4331..4374
-- CHECK: ProcessStatement@4377..4421
-- CHECK: ArchitectureBody@
-- CHECK: ExternalName@
-- CHECK: ConfigurationSpecification@
-- CHECK: ConcurrentStatements@5729..6786
-- CHECK-NEXT: ConcurrentConditionalSignalAssignment@5729..5769
-- CHECK: ComponentInstantiation@5772..5816
-- CHECK: ComponentInstantiation@5819..5886
-- CHECK: BlockStatement@5889..6000
-- CHECK: ForGenerate@6003..6097
-- CHECK: IfGenerate@6100..6298
-- CHECK: CaseGenerate@6301..6390
-- CHECK: ProcessStatement@6393..6716
-- CHECK: ProcessStatement@6719..6786
-- CHECK: ClosingName@
-- CHECK: ConfigurationDeclaration@
-- CHECK: BlockConfiguration@6856..6997
-- CHECK: ComponentConfiguration@6868..6917
-- CHECK: BlockConfiguration@6922..6986
-- CHECK: ComponentConfiguration@6940..6973
-- CHECK: PackageInstantiation@
-- CHECK: VerificationUnit@
-- CHECK-NOT: Error@
-- CHECK-NOT: missing
-- CHECK-NOT: error[
