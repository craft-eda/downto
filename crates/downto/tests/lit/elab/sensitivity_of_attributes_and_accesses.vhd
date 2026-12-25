-- The rule of LRM 10.2 is applied to the prefix of an attribute that denotes
-- no signal: a user-defined one, of the name of an attribute of 16.2.4 too,
-- as well as 'PATH_NAME, whose values do not depend on that of the signal.
-- The prefix of 'SUBTYPE can be the name of an implicit signal.
-- The expressions in a name of an object an access value designates are
-- expressions of the name like others.
-- RUN: downto elab --top work.e t.vhd | FileCheck %s
-- CHECK:   user: assignment
-- CHECK-NEXT:     sensitivity s
-- CHECK-NOT: '
-- CHECK:   user_quiet: assignment
-- CHECK-NEXT:     sensitivity s
-- CHECK-NOT: '
-- CHECK:   path: assignment
-- CHECK-NEXT:     sensitivity s
-- CHECK-NOT: '
-- CHECK:   subtype_length: assignment
-- CHECK-NEXT:     sensitivity v'delayed
-- CHECK-NEXT:     drives
-- CHECK:   designated: process
-- CHECK-NEXT:     sensitivity all: i, j
-- CHECK-NOT: '
-- FILE: t.vhd
entity e is end entity;
architecture a of e is
  attribute mark : integer;
  attribute quiet : integer;
  type ptr is access bit_vector;
  type ptrs is array (0 to 3) of ptr;
  signal s : bit;
  signal i, j : integer range 0 to 3;
  signal x, y, z, l : integer;
  signal v : bit_vector(0 to 3);
  signal q : bit;
  attribute mark of s : signal is 3;
  attribute quiet of s : signal is 4;
begin
  user : x <= s'mark;
  user_quiet : y <= s'quiet;
  path : z <= s'path_name'length;
  subtype_length : l <= v'delayed(1 ns)'subtype'length;
  designated : process (all) is
    variable p : ptrs;
  begin
    q <= p(i).all(j);
  end process;
end architecture;
