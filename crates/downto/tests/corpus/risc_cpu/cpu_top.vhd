library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library cpu_lib;
use cpu_lib.isa_pkg.all;

package programs is
  type program_kind is (SUM_SERIES, FIBONACCI, MEMCOPY);

  function sum_series(n : natural) return program;
  function fibonacci(n : natural) return program;
  function memcopy(n : natural) return program;
  function assemble(kind : program_kind; n : natural) return program;
  function fill(p : program; depth : positive) return program;
  function expected(kind : program_kind; n : natural) return natural;
end package programs;

package body programs is
  function sum_series(n : natural) return program is
  begin
    return (
      addi(1, 0, 0),
      addi(2, 0, n),
      alu(F_ADD, 1, 1, 2),
      addi(2, 2, -1),
      bne(2, 0, -3),
      sw(0, 1, 0),
      lw(5, 0, 0),
      alu(F_ADD, 6, 5, 5),
      sw(0, 6, 1),
      halt);
  end function;

  function fibonacci(n : natural) return program is
  begin
    return (
      0 => addi(1, 0, 0),
      1 => addi(2, 0, 1),
      2 => addi(3, 0, n),
      3 => beq(3, 0, 5),
      4 => alu(F_ADD, 4, 1, 2),
      5 => alu(F_ADD, 1, 2, 0),
      6 => alu(F_OR, 2, 4, 0),
      7 => addi(3, 3, -1),
      8 => jmp(-6),
      9 => sw(0, 1, 0),
      10 => halt);
  end function;

  function memcopy(n : natural) return program is
    variable p : program(0 to 3 * n + 3);
  begin
    p(0) := lui(7, 1);
    for i in 0 to n - 1 loop
      p(1 + 3 * i) := addi(1, 0, i + 3);
      p(2 + 3 * i) := sw(0, 1, 16 + i);
      p(3 + 3 * i) := lw(2, 0, 16 + i);
    end loop;
    p(3 * n + 1) := alu(F_SLL, 3, 2, 1);
    p(3 * n + 2) := sw(0, 3, 0);
    p(3 * n + 3) := halt;
    return p;
  end function;

  function assemble(kind : program_kind; n : natural) return program is
  begin
    case kind is
      when SUM_SERIES => return sum_series(n);
      when FIBONACCI  => return fibonacci(n);
      when MEMCOPY    => return memcopy(n);
    end case;
  end function;

  function fill(p : program; depth : positive) return program is
    variable rom : program(0 to depth - 1) := (others => halt);
  begin
    assert p'length <= depth
      report "program of " & integer'image(p'length) & " words exceeds ROM" severity failure;
    rom(0 to p'length - 1) := p;
    return rom;
  end function;

  function expected(kind : program_kind; n : natural) return natural is
    variable a, b, t : natural := 0;
  begin
    case kind is
      when SUM_SERIES =>
        return n * (n + 1) / 2;
      when FIBONACCI =>
        b := 1;
        for i in 1 to n loop
          t := a + b;
          a := b;
          b := t;
        end loop;
        return a;
      when MEMCOPY =>
        return ((n + 2) * 2 ** (n + 2)) mod 2 ** XLEN;
    end case;
  end function;
end package body programs;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

library cpu_lib;
use cpu_lib.isa_pkg.all;
use work.programs.all;

entity cpu_top is
  generic (
    ADDR_BITS : positive := 6;
    KIND      : program_kind := SUM_SERIES;
    N         : natural := 10
  );
  port (
    clk    : in  std_ulogic;
    rst    : in  std_ulogic;
    halted : out std_ulogic;
    result : out word
  );
end entity cpu_top;

architecture rtl of cpu_top is
  constant DEPTH : positive := 2 ** ADDR_BITS;
  constant ROM   : program(0 to DEPTH - 1) := fill(assemble(KIND, N), DEPTH);

  signal ram        : program(0 to DEPTH - 1) := (others => (others => '0'));
  signal imem_addr  : unsigned(ADDR_BITS - 1 downto 0);
  signal dmem_addr  : unsigned(ADDR_BITS - 1 downto 0);
  signal dmem_wdata : word;
  signal dmem_we    : std_ulogic;
  signal dmem_rdata : word;
begin
  cpu : entity cpu_lib.core(pipelined)
    generic map (ADDR_BITS => ADDR_BITS)
    port map (
      clk        => clk,
      rst        => rst,
      imem_addr  => imem_addr,
      imem_data  => ROM(to_integer(imem_addr)),
      dmem_addr  => dmem_addr,
      dmem_wdata => dmem_wdata,
      dmem_we    => dmem_we,
      dmem_rdata => dmem_rdata,
      halted     => halted
    );

  data_memory : process (clk) is
  begin
    if rising_edge(clk) then
      if dmem_we = '1' then
        ram(to_integer(dmem_addr)) <= dmem_wdata;
      end if;
    end if;
  end process data_memory;

  dmem_rdata <= ram(to_integer(dmem_addr));
  result     <= ram(0);
end architecture rtl;
