program main
    use iso_fortran_env, only: int64
    use my_strings
    implicit none
    integer :: unit, ios
    character(len=1024) :: line
    character(len=:),allocatable :: tokens(:)
    integer(int64) :: acc,accp
    integer :: pos, p0, doit, i,j,k
    character :: op1, op2
    integer(int64) :: arg1, arg2
    integer(int64),allocatable :: arg1s(:), arg2s(:)
    integer(int64), allocatable :: accs(:)
    integer(int64), allocatable :: accsn(:)
    integer :: accs_used, accsn_used
    character, allocatable :: op1s(:), op2s(:)
    acc = 2026
    allocate(op1s(0))
    allocate(op2s(0))
    allocate(arg1s(0))
    allocate(arg2s(0))
    ! allocate(character(len=30) :: tokens(10))
    open(newunit=unit, file='input.txt', status='old', action='read')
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
    allocate(accs(1000000))
    accs_used = 1
    accs(1) = 2026
    accsn_used = 0
    allocate(accsn(1000000))
    do i=1,size(arg1s),1
        accsn_used = 0
        if (op2s(i) == '!') then
                if (op1s(i) == "+") then
                        forall (j=1:accs_used) accsn(j) = accs(j) - arg1s(i)
                        accsn_used = accs_used
                end if
                if (op1s(i) == "-") then
                        forall (j=1:accs_used) accsn(j) = arg1s(i) - accs(j)
                        accsn_used = accs_used
                end if
        end if 
        if (op2s(i) == '>') then
                do j=1,accs_used
                        acc = accs(j)
                        if (op1s(i) == "+") then
                                accp = acc - arg1s(i)
                        end if
                        if (op1s(i) == "-") then
                                accp = arg1s(i) - acc
                        end if
                        if (accp > arg2s(i)) then
                                accsn_used = accsn_used + 1
                                accsn(accsn_used) = accp
                        end if
                        if (acc <= arg2s(i)) then
                                accsn_used = accsn_used + 1
                                accsn(accsn_used) = acc
                        end if
                end do
        end if
        if (op2s(i) == '<') then
                do j=1,accs_used
                        acc = accs(j)
                        if (op1s(i) == "+") then
                                accp = acc - arg1s(i)
                        end if
                        if (op1s(i) == "-") then
                                accp = arg1s(i) - acc
                        end if
                        if (accp < arg2s(i)) then
                                accsn_used = accsn_used + 1
                                accsn(accsn_used) = accp
                        end if
                        if (acc >= arg2s(i)) then
                                accsn_used = accsn_used + 1
                                accsn(accsn_used) = acc
                        end if
                end do
        end if
        accs_used=0
        outer: do j=1,accsn_used
                        do k=1,accs_used
                                if (accsn(j) == accs(k)) then
                                        cycle outer
                                end if
                        end do
                        accs_used = accs_used + 1
                        accs(accs_used) = accsn(j)
        end do outer
        write(*,*)'[',i,'/',size(arg1s),']',accs_used
    end do
    write(*,*)accs_used
    write(*,*)accs(1:accs_used)
end program main

