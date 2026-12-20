-- Microcoded sequencer and datapath. A start pulse dispatches the macro
-- operation to its microprogram, which runs until a done microinstruction.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library ucode_lib;
use ucode_lib.ucode_pkg.all;
use ucode_lib.ucode_rom_pkg.all;

entity ucode_seq is
  generic (
    STACK_DEPTH : positive := 2
  );
  port (
    clk    : in  std_ulogic;
    rst    : in  std_ulogic;
    start  : in  std_ulogic;
    opcode : in  macro_op_t;
    a_in   : in  data_t;
    b_in   : in  data_t;
    result : out data_t;
    done   : out std_ulogic;
    busy   : out std_ulogic;
    cycles : out natural
  );
end entity ucode_seq;

architecture rtl of ucode_seq is
  type stack_t is array (0 to STACK_DEPTH - 1) of uaddr_t;

  signal running : boolean := false;
  signal upc     : uaddr_t := 0;
  signal regs    : reg_file_t := (others => (others => '0'));
  signal stack   : stack_t := (others => 0);
  signal sp      : natural range 0 to STACK_DEPTH := 0;
  signal count   : natural range 0 to LOOP_COUNT := 0;
  signal steps   : natural := 0;
begin
  busy   <= '1' when running else '0';
  cycles <= steps;

  engine : process (clk) is
    variable u   : uinstr_t;
    variable a   : data_t;
    variable b   : data_t;
    variable nxt : uaddr_t;
  begin
    if rising_edge(clk) then
      done <= '0';
      if rst = '1' then
        running <= false;
        sp      <= 0;
        steps   <= 0;
      elsif not running then
        if start = '1' then
          regs    <= (r_a => a_in, r_b => b_in, others => (others => '0'));
          upc     <= DISPATCH(opcode);
          running <= true;
          steps   <= 0;
        end if;
      else
        u := CONTROL_STORE(upc);
        a := regs(u.src_a);
        b := regs(u.src_b);
        steps <= steps + 1;
        if u.alu /= alu_nop then
          regs(u.dst) <= alu(u.alu, a, b);
        end if;
        if u.load_count then
          count <= LOOP_COUNT;
        end if;
        nxt := upc + 1 when upc < UADDR_MAX else 0;
        case u.seq is
          when seq_next => null;
          when seq_jump => nxt := u.target;
          when seq_branch =>
            if holds(u.cond, a, b) then
              nxt := u.target;
            end if;
          when seq_call =>
            assert sp < STACK_DEPTH report "micro stack overflow" severity failure;
            stack(sp) <= upc + 1;
            sp  <= sp + 1;
            nxt := u.target;
          when seq_return =>
            assert sp > 0 report "micro stack underflow" severity failure;
            nxt := stack(sp - 1);
            sp  <= sp - 1;
          when seq_loop =>
            -- The counter is decremented on every pass; the last pass
            -- falls through.
            if count > 1 then
              nxt := u.target;
            end if;
            count <= count - 1;
          when seq_done =>
            result  <= regs(r_acc);
            done    <= '1';
            running <= false;
        end case;
        upc <= nxt;
      end if;
    end if;
  end process engine;
end architecture rtl;
