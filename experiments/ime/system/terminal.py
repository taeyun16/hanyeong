"""Read one test line from a dedicated terminal. Never evaluate or save its text."""
import os
import select
import sys


def main():
    if len(sys.argv) != 2 or not sys.stdin.isatty():
        sys.exit("전용 터미널에서 결과 파일 경로를 지정해 실행하세요.")
    fd = os.open(sys.argv[1], os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, "w", encoding="ascii") as report:
        print("한영 입력 확인  /  Rex  ·  명령을 실행하지 않습니다.")
        print("Hanyeong Lab에서 다음 키를 누르세요. R과 K는 Shift 없이 누르세요.")
        print("Shift + Space → R K → Shift + Space → R K → Enter")
        print("예상 결과  가rk   (3분 후 종료)\n한영 검사 > ", end="", flush=True)
        status = "timeout"
        try:
            if select.select([sys.stdin], [], [], 180)[0]:
                line = sys.stdin.buffer.readline(64)
                status = {"가rk\n".encode(): "match", "rk가\n".encode(): "reverse"}.get(line, "mismatch")
        except KeyboardInterrupt:
            status = "cancelled"
        print(status, file=report, flush=True)
        print("일치" if status == "match" else "시험 종료")


if __name__ == "__main__":
    main()
