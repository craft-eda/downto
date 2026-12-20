-- Multi-cycle accumulator CPU: fetch, execute, and a halted state.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library cpu_lib;
use cpu_lib.accum_isa_pkg.all;

entity accum_cpu is
  generic (
    DATA_DEPTH : positive := 16
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    imem_addr : out std_ulogic_vector(ADDR_BITS - 1 downto 0);
    imem_data : in  word_t;
    out_data  : out word_t;
    out_valid : out std_ulogic;
    halted    : out std_ulogic;
    retired   : out natural
  );
end entity accum_cpu;

architecture rtl of accum_cpu is
  type state_t is (s_fetch, s_execute, s_halted);
  type dmem_t is array (0 to DATA_DEPTH - 1) of word_t;

  signal state : state_t := s_fetch;
  signal pc    : unsigned(ADDR_BITS - 1 downto 0) := (others => '0');
  signal ir    : word_t := ZERO_WORD;
  signal acc   : word_t := ZERO_WORD;
  signal dmem  : dmem_t := (others => ZERO_WORD);
  signal count : natural := 0;
begin
  imem_addr <= std_ulogic_vector(pc);
  halted    <= '1' when state = s_halted else '0';
  retired   <= count;

  control : process (clk) is
    variable instr   : instr_t;
    variable mem     : word_t;
    variable result  : word_t;
    variable taken   : boolean;
    variable next_pc : unsigned(ADDR_BITS - 1 downto 0);
  begin
    if rising_edge(clk) then
      out_valid <= '0';
      if rst = '1' then
        state <= s_fetch;
        pc    <= (others => '0');
        acc   <= ZERO_WORD;
        count <= 0;
      else
        case state is
          when s_fetch =>
            ir    <= imem_data;
            state <= s_execute;
          when s_execute =>
            instr := decode(ir);
            mem   := dmem(instr.operand mod DATA_DEPTH);
            with instr.op select result :=
              mem                                                   when op_lda,
              std_ulogic_vector(to_unsigned(instr.operand, DATA_BITS)) when op_ldi,
              std_ulogic_vector(unsigned(acc) + unsigned(mem))      when op_add,
              std_ulogic_vector(unsigned(acc) - unsigned(mem))      when op_sub,
              acc and mem                                           when op_and,
              acc or mem                                            when op_or,
              acc xor mem                                           when op_xor,
              acc(DATA_BITS - 2 downto 0) & '0'                     when op_shl,
              '0' & acc(DATA_BITS - 1 downto 1)                     when op_shr,
              acc                                                   when others;
            acc <= result;
            if instr.op = op_sta then
              dmem(instr.operand mod DATA_DEPTH) <= acc;
            end if;
            if instr.op = op_out then
              out_data  <= acc;
              out_valid <= '1';
            end if;
            taken := instr.op = op_jmp
                     or (instr.op = op_jz and acc = ZERO_WORD)
                     or (instr.op = op_jn and acc(acc'left) = '1');
            next_pc := to_unsigned(instr.operand, ADDR_BITS) when taken else pc + 1;
            pc    <= next_pc;
            count <= count + 1;
            if instr.op = op_halt then
              state <= s_halted;
            else
              state <= s_fetch;
            end if;
          when s_halted =>
            null;
        end case;
      end if;
    end if;
  end process control;
end architecture rtl;
