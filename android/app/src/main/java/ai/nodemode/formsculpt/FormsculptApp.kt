package ai.nodemode.formsculpt

import android.app.Application

class FormsculptApp : Application() {
    val engine: Engine by lazy { Engine(this) }
}
