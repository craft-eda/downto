-- In strict mode a process with `all` can be a parent of a subprogram of its
-- own design unit that reads a signal, and of one of the entity that reads
-- none or its formal parameters only (LRM 11.3). A process of the entity can
-- be one of those of the entity.
-- RUN: downto eval --strict t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
entity e is
  port (p : in bit; v : in bit_vector(0 to 1));
  impure function reader return bit is begin return p; end function;
  impure function none return integer is begin return v'length; end function;
  procedure given (signal z : in bit; variable o : out bit) is begin o := z; end procedure;
begin
  own : process (all) begin assert reader = '0'; end process;
end entity;
architecture a of e is
  impure function local return bit is begin return p; end function;
begin
  p1 : process (all) variable k : integer; begin k := none; end process;
  p2 : process (all) variable k : bit; begin given(p, k); end process;
  p3 : process (all) variable k : bit; begin k := local; end process;
end architecture;
