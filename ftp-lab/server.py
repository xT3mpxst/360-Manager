import logging
from pathlib import Path

from pyftpdlib.authorizers import DummyAuthorizer
from pyftpdlib.handlers import FTPHandler
from pyftpdlib.servers import FTPServer


STORAGE = Path(__file__).resolve().parent / "storage"


class LabFTPHandler(FTPHandler):
    # pyftpdlib envía la última línea del saludo al terminar on_connect.
    banner = "Servidor listo."

    def on_connect(self):
        self.respond("220-Welcome to 360 Manager.")
        self.respond(" Local Testing FTP Server.")

    def handle_auth_success(self, home, password, msg_login):
        self.respond("230-Access granted.")
        self.respond(" Available directories: /Hdd y /Usb0.")
        super().handle_auth_success(home, password, msg_login)


def main():
    for directory in ("Hdd/Content", "Hdd/Games", "Usb0"):
        (STORAGE / directory).mkdir(parents=True, exist_ok=True)

    authorizer = DummyAuthorizer()
    authorizer.add_user(
        "xbox", "test123", str(STORAGE), perm="elradfmw", msg_login="Sesion iniciada."
    )
    LabFTPHandler.authorizer = authorizer

    logging.basicConfig(
        level=logging.DEBUG,
        format="%(asctime)s %(levelname)s %(message)s",
    )
    server = FTPServer(("127.0.0.1", 2121), LabFTPHandler)
    server.serve_forever()


if __name__ == "__main__":
    main()
