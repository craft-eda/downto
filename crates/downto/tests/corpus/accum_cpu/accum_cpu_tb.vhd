-- Runs the assembled program on the CPU and compares every output with an
-- instruction-level reference interpreter.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library cpu_lib;
use cpu_lib.accum_isa_pkg.all;
use work.accum_prog_pkg.all;

entity accum_cpu_tb is
  generic (
    SUM_N : natural := 10;
    FIB_N : natural := 8
  );
end entity accum_cpu_tb;

architecture sim of accum_cpu_tb is
  constant PROGRAM    : program_t := make_program(SUM_N, FIB_N);
  constant DATA_DEPTH : positive  := 16;
  constant MAX_OUT    : positive  := 64;

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal imem_addr : std_ulogic_vector(ADDR_BITS - 1 downto 0);
  signal imem_data : word_t;
  signal out_data  : word_t;
  signal out_valid : std_ulogic;
  signal halted    : std_ulogic;
  signal retired   : natural;
  signal running   : boolean := true;

  function width_of(s : string) return natural is
  begin
    return s'length;
  end function width_of;

  -- Reference interpreter: executes the program to completion and returns
  -- the output words and the number of retired instructions.
  procedure interpret(constant prog    : in    program_t;
                      variable outputs : inout word_array;
                      variable n_out   : out   natural;
                      variable steps   : out   natural) is
    type mem_t is array (0 to DATA_DEPTH - 1) of word_t;
    variable mem   : mem_t := (others => ZERO_WORD);
    variable acc   : word_t := ZERO_WORD;
    variable pc    : natural := 0;
    variable i     : instr_t;
    variable m     : word_t;
    variable count : natural := 0;
    variable outs  : natural := 0;
  begin
    run : loop
      i := decode(rom_read(prog, pc));
      m := mem(i.operand mod DATA_DEPTH);
      count := count + 1;
      pc := (pc + 1) mod 2 ** ADDR_BITS;
      case i.op is
        when op_nop  => null;
        when op_lda  => acc := m;
        when op_ldi  => acc := std_ulogic_vector(to_unsigned(i.operand, DATA_BITS));
        when op_sta  => mem(i.operand mod DATA_DEPTH) := acc;
        when op_add  => acc := std_ulogic_vector(unsigned(acc) + unsigned(m));
        when op_sub  => acc := std_ulogic_vector(unsigned(acc) - unsigned(m));
        when op_and  => acc := acc and m;
        when op_or   => acc := acc or m;
        when op_xor  => acc := acc xor m;
        when op_shl  => acc := std_ulogic_vector(shift_left(unsigned(acc), 1));
        when op_shr  => acc := std_ulogic_vector(shift_right(unsigned(acc), 1));
        when op_jmp  => pc := i.operand;
        when op_jz   => if acc = ZERO_WORD then pc := i.operand; end if;
        when op_jn   => if acc(acc'left) = '1' then pc := i.operand; end if;
        when op_out  =>
          outputs(outs) := acc;
          outs := outs + 1;
        when op_halt => exit run;
      end case;
      assert count < 10_000 report "reference did not halt" severity failure;
    end loop run;
    n_out := outs;
    steps := count;
  end procedure interpret;
begin
  clk <= not clk after 5 ns when running else '0';

  imem_data <= rom_read(PROGRAM, to_integer(unsigned(imem_addr)));

  dut : entity cpu_lib.accum_cpu
    generic map (DATA_DEPTH => DATA_DEPTH)
    port map (clk => clk, rst => rst, imem_addr => imem_addr, imem_data => imem_data,
              out_data => out_data, out_valid => out_valid, halted => halted,
              retired => retired);

  check : process is
    variable expected : word_array(0 to MAX_OUT - 1);
    variable n_exp    : natural;
    variable steps    : natural;
    variable seen     : natural := 0;
    variable listing  : natural := 0;
  begin
    for a in PROGRAM'range loop
      listing := listing + width_of(to_string(PROGRAM(a)));
      assert decode(encode(PROGRAM(a))) = PROGRAM(a)
        report "encode/decode mismatch at " & integer'image(a) severity failure;
    end loop;
    assert mnemonic(op_xor) = "xor" severity failure;
    assert to_string(ldi(7)) = "ldi 7" severity failure;
    assert uses_memory(op_add) and not uses_memory(op_jmp) severity failure;
    report "program of " & integer'image(PROGRAM'length) & " instructions, "
      & integer'image(listing) & " listing characters";

    interpret(prog => PROGRAM, outputs => expected, n_out => n_exp, steps => steps);

    wait for 12 ns;
    rst <= '0';
    loop
      wait until rising_edge(clk);
      if out_valid = '1' then
        assert seen < n_exp report "unexpected extra output" severity failure;
        assert out_data = expected(seen)
          report "output " & integer'image(seen) & ": got "
            & integer'image(to_integer(unsigned(out_data))) & ", expected "
            & integer'image(to_integer(unsigned(expected(seen))))
          severity failure;
        seen := seen + 1;
      end if;
      exit when halted = '1';
    end loop;
    assert seen = n_exp
      report "saw " & integer'image(seen) & " outputs, expected " & integer'image(n_exp)
      severity failure;
    assert retired = steps
      report "retired " & integer'image(retired) & ", expected " & integer'image(steps)
      severity failure;
    report "accum_cpu: PASS";
    running <= false;
    -- The clock stops after its pending edge.
    wait for 10 ns;
    std.env.finish;
  end process check;
end architecture sim;
