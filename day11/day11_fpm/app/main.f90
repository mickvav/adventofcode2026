module simp
public simplify
contains
subroutine simplify(op1s,op2s,arg1s, arg2s, tgt)
    use iso_fortran_env, only: int64
    implicit none
    integer(int64), allocatable, intent(inout) :: arg1s(:), arg2s(:)
    character, allocatable, intent(inout) :: op1s(:), op2s(:)
    integer(int64),intent(inout) :: tgt
    integer :: i,j
    ! '+' 
    ! acc = acc + x
    do i=1,size(op1s)
        if (op2s(i) == '!' .and. op1s(i) == '+') then
            do j=1,i
                if (.not.(op2s(j) == '!')) then
                    arg2s(j) = arg2s(j) - arg1s(i)
                end if
            end do
            tgt = tgt - arg1s(i)
            arg1s(i) = 0
       end if
   end do
end subroutine

end module simp
program main
    use iso_fortran_env, only: int64
    use my_strings
    use ranges
    use linked_list_mod
    use simp

    implicit none
    integer :: unit, ios
    character(len=1024) :: line
    character(len=:),allocatable :: tokens(:)
    integer(int64) :: acc,accp
    integer :: pos, p0, doit, i,j,k
    character :: op1, op2
    integer(int64) :: arg1, arg2, tgt
    integer(int64),allocatable :: arg1s(:), arg2s(:)
    integer(int64), allocatable :: accs(:)
    integer(int64), allocatable :: accsn(:)
    
    type(range), allocatable :: raccs(:)
    type(range), allocatable :: raccsn(:)
    integer :: accs_used, accsn_used
    character, allocatable :: op1s(:), op2s(:)

    acc = 2026
    allocate(op1s(0))
    allocate(op2s(0))
    allocate(arg1s(0))
    allocate(arg2s(0))
    ! allocate(character(len=30) :: tokens(10))
    open(newunit=unit, file='../input.txt', status='old', action='read')
    do
        read(unit, '(A)', iostat=ios) line
        if (ios /= 0) exit
        pos = 0
        op2 = '!'
        call split(line, tokens, " ")
        op1 = tokens(4)
        if (op1 == '+') then
                read(tokens(5), *, iostat=ios) arg1
        endif
        if (op1 == '-') then
                read(tokens(3), *, iostat=ios) arg1
        endif
        
        if (tokens(6) == "if" ) then
                write(*,*)'<> detected', tokens(8), tokens(9)
                op2 = tokens(8)
                read(tokens(9), *, iostat=ios) arg2
        endif
        print '(A)', trim(line)
        write(*,*) op1, arg1, op2, arg2
        op1s = [op1, op1s]
        op2s = [op2, op2s]
        arg1s = [arg1, arg1s]
        arg2s = [arg2, arg2s]
        doit = 1
        if (op2 == '>' .and. acc <= arg2) then
                doit = 0
        endif
        if (op2 == '<' .and. acc >= arg2) then
                doit = 0
        endif
        write(*,*)'arg1: ', arg1
        if (op1 == '+' .and. doit == 1) then
                acc = acc + arg1
        endif
        if (op1 == '-' .and. doit == 1) then
                acc = arg1 - acc
        endif
        write(*,*)acc
    end do
    write(*,*)acc
    close(unit)
! Part 2
    tgt = 2026
    ! call simplify(op1s, op2s, arg1s, arg2s, tgt)
    allocate(raccs(1))
    raccs(1)%vmin = tgt
    raccs(1)%count = 1
    raccs(1)%vmax = tgt
    do i=1,size(arg1s),1
        if (op2s(i) == '!') then
            if (op1s(i) == '+') then
                raccsn = rangeset_plus(raccs, -arg1s(i))
            end if
            if (op1s(i) == '-') then
                raccsn = rangeset_iminus(raccs, arg1s(i))
            end if
        else
            raccsn = rangeset_cond(raccs, arg1s(i), op1s(i), op2s(i), arg2s(i))
        end if
        if (.not. (rangeset_full_count(raccsn) == rangeset_full_size(raccsn))) then
                unite_enabled = 0
                 if (op2s(i) == '!') then
            if (op1s(i) == '+') then
                raccsn = rangeset_plus(raccs, -arg1s(i))
            end if
            if (op1s(i) == '-') then
                raccsn = rangeset_iminus(raccs, arg1s(i))
            end if
        else
            raccsn = rangeset_cond(raccs, arg1s(i), op1s(i), op2s(i), arg2s(i))
        end if
             unite_enabled = 1
                !raccsn = sll_filter(raccsn)
        end if


        !if (mod(i,10) == 1) then
        !write(*,*)'Filtering'
        !write(*,*)'[ ',i,'/',size(arg1s),']', rangeset_full_size(raccsn), ' ', size(raccsn)
        ! raccsn = sll_filter(raccsn)
        write(*,*)'[ ',i,'/',size(arg1s),']', rangeset_full_size(raccsn), ' ', rangeset_full_count(raccsn), ' ', size(raccsn)
        !write(*,*)'Done'
        !end if
        !write(*,*)'[ ',i,'/',size(arg1s),']', rangeset_full_size(raccsn), ' ',&
        !size(raccsn), ' ',        real(size(raccsn),8)/real(size(raccs),8)
        raccs = raccsn
    end do

end program main

