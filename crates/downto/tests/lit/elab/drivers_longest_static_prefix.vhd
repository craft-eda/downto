-- A process has a driver for each scalar subelement of the longest static
-- prefix of each target of its signal assignments (LRM 8.1, 14.7.2), shown
-- as the parts of each signal it covers: an index, slice or element with
-- static expressions names its part, through an alias the part of the
-- signal the alias denotes (6.6.2), each element of an aggregate target its
-- own (10.5.2.1), and a name with an index that is not static the whole
-- prefix. An assignment of only unaffected is as a null statement and adds
-- no driver, nor does a force (10.5.2.1). A procedure that the process
-- declares drives what its assignments name, and a signal actual of an out
-- formal is driven by the process that calls (4.2.2.3).
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant first : natural = 1
-- CHECK-NEXT:   signal v : bit_vector(7 downto 0)
-- CHECK-NEXT:   signal u : bit_vector(7 downto 0)
-- CHECK-NEXT:   signal p : pair
-- CHECK-NEXT:   signal ps : pairs
-- CHECK-NEXT:   signal qs : pairs
-- CHECK-NEXT:   signal m : grid
-- CHECK-NEXT:   signal w : bit
-- CHECK-NEXT:   signal x : bit
-- CHECK-NEXT:   signal y : bit
-- CHECK-NEXT:   signal z : bit
-- CHECK-NEXT:   static: process
-- CHECK-NEXT:     drives v(7)
-- CHECK-NEXT:     drives v(5 downto 1)
-- CHECK-NEXT:     drives p.hi
-- CHECK-NEXT:     drives ps(2).lo
-- CHECK-NEXT:     drives m(1, 2)
-- CHECK-NEXT:     drives x
-- CHECK-NEXT:     drives y
-- CHECK-NEXT:   dynamic: process
-- CHECK-NEXT:     variable i : integer range 0 to 7
-- CHECK-NEXT:     drives u
-- CHECK-NEXT:     drives qs
-- CHECK-NEXT:   untouched: process
-- CHECK-NEXT:   forcing: process
-- CHECK-NEXT:   nested: process
-- CHECK-NEXT:     drives w
-- CHECK-NEXT:     drives z
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type pair is record
    lo, hi : bit;
  end record;
  type pairs is array (0 to 3) of pair;
  type grid is array (0 to 1, 0 to 2) of bit;
  constant first : natural := 1;
  signal v, u : bit_vector(7 downto 0);
  signal p : pair;
  signal ps, qs : pairs;
  signal m : grid;
  signal w, x, y, z : bit;
  alias hi_v : bit_vector(3 downto 0) is v(7 downto 4);
  alias top_bit : bit is hi_v(3);
begin
  static : process is
  begin
    v(first) <= '1';
    v(3 downto 2) <= "00";
    p.hi <= '0';
    ps(2).lo <= '1';
    m(1, 2) <= '1';
    hi_v(1 downto 0) <= "11";
    top_bit <= '0';
    (x, y) <= bit_vector'("01");
    wait;
  end process;
  dynamic : process is
    variable i : natural range 0 to 7 := 0;
  begin
    u(i) <= '1';
    qs(i mod 4).hi <= '0';
    wait;
  end process;
  untouched : process is
  begin
    z <= unaffected;
    wait;
  end process;
  forcing : process is
  begin
    z <= force '1';
    wait;
  end process;
  nested : process is
    procedure set (signal s : out bit) is
    begin
      s <= '1';
    end procedure;
    procedure poke is
    begin
      z <= '1';
    end procedure;
  begin
    set(w);
    poke;
    wait;
  end process;
end architecture;
